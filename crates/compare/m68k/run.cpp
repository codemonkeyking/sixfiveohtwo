// Runs a program on a 68000 or 68030 and counts its clocks, for `make compare`
// (ADR 0205). The processor is yac68k by j3tm0t0, which is fetched and not a
// part of this repository.
//
//   run file model caches clocks
//
// The file is loaded at $1000 and begins with a routine that leaves a word in
// D0. It is called three times; for each the result and its clocks are printed.
// `caches` is on or off, and `clocks` those of a bus cycle on the 68030: 2 is a
// synchronous cycle, and 3 or more are asynchronous. Neither matters to the
// 68000, whose memory has 16 bits and no wait states.
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <vector>

#include "yac68k/m68k.h"

namespace {

constexpr uint32_t kSize = 0x100000;
constexpr uint32_t kStub = 0x400;
constexpr uint32_t kProgram = 0x1000;
constexpr uint32_t kStack = 0x80000;
constexpr uint64_t kLimit = 1000000000;

class Memory : public m68k::Bus {
public:
    std::vector<uint8_t> bytes = std::vector<uint8_t>(kSize);

    uint8_t read8(uint32_t addr, int) override { return bytes[addr % kSize]; }
    uint16_t read16(uint32_t addr, int) override {
        return (uint16_t)(bytes[addr % kSize] << 8 | bytes[(addr + 1) % kSize]);
    }
    uint32_t read32(uint32_t addr, int fc) override {
        return (uint32_t)read16(addr, fc) << 16 | read16(addr + 2, fc);
    }
    void write8(uint32_t addr, uint8_t value, int) override { bytes[addr % kSize] = value; }
    void write16(uint32_t addr, uint16_t value, int fc) override {
        write8(addr, (uint8_t)(value >> 8), fc);
        write8(addr + 1, (uint8_t)value, fc);
    }
    void write32(uint32_t addr, uint32_t value, int fc) override {
        write16(addr, (uint16_t)(value >> 16), fc);
        write16(addr + 2, (uint16_t)value, fc);
    }
};

int fail(const char* what) {
    fprintf(stderr, "run: %s\n", what);
    return 1;
}

bool prepare(m68k::Cpu& cpu, bool caches, int clocks) {
    m68k::BusClass memory;
    memory.portWidth = 32;
    memory.termination = clocks == 2 ? 1 : 0;
    const uint8_t waits = (uint8_t)(clocks == 2 ? 0 : clocks - 3);
    memory.waits.read8 = memory.waits.read16 = memory.waits.read32 = waits;
    memory.waits.write8 = memory.waits.write16 = memory.waits.write32 = waits;
    // Where the processor keeps what it knows of the memory
    alignas(void*) static unsigned char block[m68k::Cpu::extensionSize(0)];
    if (!cpu.setExtension(block, sizeof block)) return false;
    if (!cpu.setBusClass(1, memory) || !cpu.setPageClass(0, kSize >> 16, 1)) return false;
    cpu.reset();
    m68k::ControlRegisters control;
    cpu.getControlRegisters(control);
    control.cacr = caches ? 0x0101 : 0;
    return cpu.setControlRegisters(control);
}

} // namespace

int main(int argc, char** argv) {
    if (argc != 5) return fail("usage: run file model caches clocks");
    const bool is030 = strcmp(argv[2], "68030") == 0;
    if (!is030 && strcmp(argv[2], "68000") != 0) return fail("the model is 68000 or 68030");
    const bool caches = strcmp(argv[3], "on") == 0;
    const int clocks = atoi(argv[4]);
    if (clocks < 2 || clocks > 20) return fail("a bus cycle has 2 to 20 clocks");

    Memory memory;
    FILE* file = fopen(argv[1], "rb");
    if (!file) return fail("cannot read the file");
    const size_t read = fread(&memory.bytes[kProgram], 1, kStack / 2, file);
    fclose(file);
    if (read == 0) return fail("the file is empty");
    memory.write32(0, kStack, 0);
    memory.write32(4, kStub, 0);
    for (uint32_t n = 0; n < 3; n++) { // JSR $1000.L
        memory.write16(kStub + 6 * n, 0x4eb9, 0);
        memory.write32(kStub + 6 * n + 2, kProgram, 0);
    }

    m68k::Cpu cpu(&memory);
    if (is030) {
        if (!cpu.setModel(m68k::Model::M68030)) return fail("this build has no 68030");
        if (!prepare(cpu, caches, clocks)) return fail("cannot set the memory up");
    } else {
        cpu.reset();
    }
    for (uint32_t n = 0; n < 3; n++) {
        cpu.step(); // the JSR
        const uint64_t start = cpu.cycles();
        m68k::Registers r;
        for (cpu.getRegisters(r); r.pc != kStub + 6 * (n + 1); cpu.getRegisters(r)) {
            if (cpu.halted() || cpu.stopped()) return fail("the program stopped");
            if (r.pc < kProgram || r.pc >= kProgram + read) return fail("the program left its code");
            if (cpu.cycles() - start > kLimit) return fail("the program does not end");
            cpu.step();
        }
        printf("%u %llu\n", (unsigned)(r.d[0] & 0xffff), (unsigned long long)(cpu.cycles() - start));
    }
    return 0;
}
