# sixfiveohtwo — Go 6502 simulator
# Run `make` or `make help` for targets.

SHELL := /bin/bash
.DEFAULT_GOAL := help

COVER_FLOOR := 90
GO          ?= go
GOFMT       ?= gofmt
CARGO       ?= cargo

ifeq ($(shell uname -s),Darwin)
export CGO_LDFLAGS := $(strip $(CGO_LDFLAGS) -Wl,-no_warn_duplicate_libraries)
endif

ifdef NO_COLOR
USE_COLOR := 0
else
USE_COLOR := 1
endif

ifeq ($(USE_COLOR),1)
C_RESET  := \033[0m
C_BOLD   := \033[1m
C_DIM    := \033[2m
C_RED    := \033[31m
C_GREEN  := \033[32m
C_YELLOW := \033[33m
C_CYAN   := \033[36m
else
C_RESET  :=
C_BOLD   :=
C_DIM    :=
C_RED    :=
C_GREEN  :=
C_YELLOW :=
C_CYAN   :=
endif

ICON_GO   := ▶
ICON_OK   := ✓
ICON_FAIL := ✗
ICON_INFO := ℹ
ICON_TEST := 🧪
ICON_LINT := 🧹
ICON_RUN  := 🚀
ICON_HELP := 📖
ICON_FMT  := ✨

define COVER_PY
import sys
path, floor = sys.argv[1], float(sys.argv[2])
total = hit = 0
with open(path, encoding="utf-8") as handle:
    for line in handle:
        line = line.strip()
        if not line or line.startswith("mode:"):
            continue
        parts = line.split()
        statements = int(parts[-2])
        count = int(parts[-1])
        total += statements
        if count > 0:
            hit += statements
if total == 0:
    sys.exit("coverage profile has no statements")
pct = 100.0 * hit / total
if pct < floor:
    print("coverage {:.1f}% is below {:.0f}%".format(pct, floor))
    sys.exit(1)
print("coverage {:.1f}%".format(pct))
endef
export COVER_PY

.PHONY: spin sprites help cc65 clib test lint fmt bdd run lorem scroll rscroll hello wheel life ttt dots shapes mandel check functional-rom functional rust parity rust-functional rust-c-testsuite c-testsuite-fetch c-testsuite

help: ## Show available targets
	@printf '\n$(C_BOLD)$(ICON_HELP)  sixfiveohtwo$(C_RESET)  $(C_DIM)make <target>$(C_RESET)\n\n'
	@awk 'BEGIN {FS = ":.*##"} \
		/^[a-zA-Z0-9_-]+:.*##/ { \
			printf "  $(C_CYAN)%-12s$(C_RESET) %s\n", $$1, $$2 \
		}' $(MAKEFILE_LIST)
	@printf '\n'

CC65_VERSION := V2.19
CC65_REPO    := https://github.com/cc65/cc65.git
CC65_DIR     := $(CURDIR)/tools/cc65
CC65_STAMP   := $(CC65_DIR)/.version
export GO65_CC65 ?= $(CC65_DIR)

cc65: ## Build the pinned cc65 C toolchain into tools/cc65 (ADR 0071)
	@if [ -f "$(CC65_STAMP)" ] && [ "$$(cat "$(CC65_STAMP)")" = "$(CC65_VERSION)" ]; then \
		printf '$(C_GREEN)$(ICON_OK)$(C_RESET)  cc65 $(CC65_VERSION) already built\n'; \
		exit 0; \
	fi; \
	command -v cc >/dev/null 2>&1 || { printf '$(C_RED)$(ICON_FAIL)$(C_RESET)  cc65 needs a host C compiler (cc)\n'; exit 1; }; \
	printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)building cc65 $(CC65_VERSION)$(C_RESET)\n'; \
	src="$(CURDIR)/tools/cc65-src"; \
	rm -rf "$$src" "$(CC65_DIR)"; \
	git -c advice.detachedHead=false clone --quiet --depth 1 --branch $(CC65_VERSION) $(CC65_REPO) "$$src" && \
	$(MAKE) -s -C "$$src" -j4 PREFIX="$(CC65_DIR)" >/dev/null && \
	$(MAKE) -s -C "$$src" install PREFIX="$(CC65_DIR)" >/dev/null && \
	rm -rf "$$src" && \
	printf '%s' "$(CC65_VERSION)" > "$(CC65_STAMP)" && \
	printf '$(C_GREEN)$(ICON_OK)$(C_RESET)  cc65 $(CC65_VERSION) in tools/cc65\n'

CLIB_SRC := $(wildcard lib/go65/*.s lib/go65/*.c)
CLIB_OUT := $(CC65_DIR)/go65

clib: cc65 ## Build the go65 C runtime into tools/cc65/go65 (go65.lib, go65.cfg, go65.h, go65sys.h)
	@set -e; \
	bin="$(CC65_DIR)/bin"; out="$(CLIB_OUT)"; obj="$$out/obj"; \
	mkdir -p "$$obj" "$$out/include"; \
	for src in $(CLIB_SRC); do \
		base=$$(basename "$$src"); \
		"$$bin/cl65" -t none -O -I include -c -o "$$obj/$${base%.*}.o" "$$src"; \
	done; \
	cp "$(CC65_DIR)/share/cc65/lib/none.lib" "$$out/go65.lib.tmp"; \
	"$$bin/ar65" a "$$out/go65.lib.tmp" "$$obj"/*.o; \
	mv "$$out/go65.lib.tmp" "$$out/go65.lib"; \
	cp lib/go65/go65.cfg "$$out/go65.cfg"; \
	cp include/go65.h include/go65sys.h "$$out/include/"; \
	printf '$(C_GREEN)$(ICON_OK)$(C_RESET)  go65 C runtime in tools/cc65/go65\n'

# The packages test in parallel, each with its own coverage profile and floor.
# Coverage counts with mode "set": "atomic" made internal/computer 8x slower.
test: clib ## Run unit tests with 90% statement coverage
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_TEST)  Go tests (≥$(COVER_FLOOR)%% statements)$(C_RESET)\n'
	@tmpdir="$${TMPDIR:-/tmp}"; \
	work="$$(mktemp -d "$${tmpdir%/}/go65-test.XXXXXX")" || exit 1; \
	pids=""; \
	trap 'rm -rf "$$work"' EXIT; \
	trap 'kill $$pids 2>/dev/null; exit 130' INT TERM; \
	set --; \
	for spec in \
		"./internal/cpu ./internal/cpu/..." \
		"./internal/computer ./internal/computer" \
		"./internal/assemble ./internal/assemble" \
		"./internal/load ./internal/load" \
		"./internal/display ./internal/display" \
		"./internal/clock ./internal/clock" \
		"./internal/sound ./internal/sound" \
		"./internal/movie ./internal/movie" \
		"./internal/keyboard ./internal/keyboard" \
		"./internal/osfs ./internal/osfs" \
		"./internal/cc ./internal/cc" \
		"./internal/text ./internal/text" \
		"./internal/video ./internal/video" \
		"./internal/monitor ./internal/monitor" \
		"./cmd/go65 ./cmd/go65"; do \
		pkg="$${spec%% *}"; coverpkg="$${spec#* }"; \
		safe=$$(printf '%s' "$$pkg" | tr '/.' '__'); \
		$(GO) test "$$pkg" -coverpkg="$$coverpkg" -covermode=set -coverprofile="$$work/$$safe.out" >"$$work/$$safe.log" 2>&1 & \
		pids="$$pids $$!"; \
		set -- "$$@" "$$!:$$pkg:$$safe"; \
	done; \
	fail=0; \
	for job in "$$@"; do \
		IFS=: read -r pid pkg safe <<<"$$job"; \
		printf '$(C_DIM)    %s$(C_RESET)\n' "$$pkg"; \
		if wait "$$pid"; then status=0; else status=1; fi; \
		cat "$$work/$$safe.log"; \
		if [ "$$status" -ne 0 ]; then \
			printf '$(C_RED)$(ICON_FAIL)$(C_RESET)  %s tests failed\n' "$$pkg"; \
			fail=1; \
		elif out=$$(printf '%s\n' "$$COVER_PY" | python3 - "$$work/$$safe.out" "$(COVER_FLOOR)"); then \
			printf '$(C_GREEN)$(ICON_OK)$(C_RESET)  %s %s\n' "$$pkg" "$$out"; \
		else \
			printf '$(C_RED)$(ICON_FAIL)$(C_RESET)  %s %s\n' "$$pkg" "$$out"; \
			fail=1; \
		fi; \
	done; \
	if [ "$$fail" -ne 0 ]; then \
		printf '$(C_RED)$(ICON_FAIL)$(C_RESET)  Go tests or coverage failed\n'; \
		exit 1; \
	fi; \
	printf '$(C_GREEN)$(ICON_OK)$(C_RESET)  Go tests passed\n'
	@$(GO) test ./rom ./internal/sound/speaker

lint: ## Format-check, go vet, and golangci-lint
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_LINT)  Go lint$(C_RESET)\n'
	@unformatted="$$($(GOFMT) -l .)"; \
	if [ -n "$$unformatted" ]; then \
		printf '%s\n' "$$unformatted"; \
		printf '$(C_RED)$(ICON_FAIL)$(C_RESET)  gofmt reported files that need formatting\n'; \
		exit 1; \
	fi
	@printf '$(C_GREEN)$(ICON_OK)$(C_RESET)  gofmt is clean\n'
	@$(GO) vet ./...
	@printf '$(C_GREEN)$(ICON_OK)$(C_RESET)  go vet passed\n'
	@lintbin=""; \
	if command -v mise >/dev/null 2>&1; then \
		root="$$(mise where golangci-lint 2>/dev/null)"; \
		if [ -n "$$root" ]; then \
			lintbin="$$(find "$$root" -type f -name golangci-lint 2>/dev/null | head -n 1)"; \
		fi; \
	fi; \
	if [ -z "$$lintbin" ] && [ -x .bin/golangci-lint ]; then \
		lintbin=".bin/golangci-lint"; \
	elif [ -z "$$lintbin" ] && command -v golangci-lint >/dev/null 2>&1; then \
		lintbin="golangci-lint"; \
	fi; \
	if [ -z "$$lintbin" ]; then \
		printf '$(C_YELLOW)$(ICON_INFO)$(C_RESET)  golangci-lint not on PATH; skipping\n'; \
		exit 0; \
	fi; \
	set +e; \
	out="$$(GOLANGCI_LINT_CACHE="$(CURDIR)/.cache/golangci" "$$lintbin" run 2>&1)"; \
	status=$$?; \
	set -e; \
	if [ "$$status" -eq 0 ]; then \
		printf '$(C_GREEN)$(ICON_OK)$(C_RESET)  golangci-lint passed\n'; \
		exit 0; \
	fi; \
	printf '%s\n' "$$out"; \
	printf '$(C_RED)$(ICON_FAIL)$(C_RESET)  golangci-lint failed\n'; \
	exit "$$status"

fmt: ## Write gofmt across the module
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_FMT)  gofmt -w$(C_RESET)\n'
	@$(GOFMT) -w .
	@printf '$(C_GREEN)$(ICON_OK)$(C_RESET)  formatted\n'

# Scenarios change directory, so they run in parallel as processes: each of
# BDD_JOBS copies of the suite claims the next scenario no other copy has.
BDD_JOBS ?= $(shell getconf _NPROCESSORS_ONLN)

bdd: clib ## Run Gherkin features with Godog, BDD_JOBS processes at once
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_TEST)  Godog features ($(BDD_JOBS) processes)$(C_RESET)\n'
	@tmpdir="$${TMPDIR:-/tmp}"; \
	work="$$(mktemp -d "$${tmpdir%/}/go65-bdd.XXXXXX")" || exit 1; \
	pids=""; \
	trap 'rm -rf "$$work"' EXIT; \
	trap 'kill $$pids 2>/dev/null; exit 130' INT TERM; \
	$(GO) test -c -o "$$work/features.test" ./features || exit 1; \
	mkdir "$$work/claims"; \
	for job in $$(seq 1 $(BDD_JOBS)); do \
		(cd features && GODOG_CLAIMS="$$work/claims" exec "$$work/features.test" -test.run='^TestFeatures$$' -test.timeout=10m >"$$work/$$job.log" 2>&1) & \
		pids="$$pids $$!"; \
	done; \
	fail=0; job=0; \
	for pid in $$pids; do \
		job=$$((job + 1)); \
		if ! wait "$$pid"; then cat "$$work/$$job.log"; fail=1; fi; \
	done; \
	if [ "$$fail" -ne 0 ]; then \
		printf '$(C_RED)$(ICON_FAIL)$(C_RESET)  Godog failed\n'; \
		exit 1; \
	fi; \
	printf '$(C_GREEN)$(ICON_OK)$(C_RESET)  Godog passed (%s scenarios)\n' "$$(ls "$$work/claims" | wc -l | tr -d ' ')"

FUNCTIONAL_ROM     := internal/cpu/testdata/6502_functional_test.bin
FUNCTIONAL_ROM_URL := https://raw.githubusercontent.com/Klaus2m5/6502_65C02_functional_tests/master/bin_files/6502_functional_test.bin

functional-rom: ## Fetch Klaus Dormann's 6502 functional test ROM (GPLv3, not committed)
	@mkdir -p $(dir $(FUNCTIONAL_ROM))
	@curl -fsSL --retry 5 -o $(FUNCTIONAL_ROM) $(FUNCTIONAL_ROM_URL)
	@printf '$(C_GREEN)$(ICON_OK)$(C_RESET)  Fetched $(FUNCTIONAL_ROM)\n'

functional: functional-rom ## Run the CPU against Klaus Dormann's functional test
	@FUNCTIONAL_TEST_REQUIRED=1 $(GO) test ./internal/cpu -run TestKlausDormannFunctional -v

# Go and Rust are compared (ADR 0133): the processors, with the functional test
# when its ROM has been fetched, the assembler and the screen (ADR 0135), sound
# (ADR 0136), the computer with its devices and ROM (ADR 0137), files, sessions
# and C (ADR 0138), whole runs of the two programs (ADR 0139), and what they read
# from the feature files (ADR 0141). C is compared when cc65 has been built.
PARITY_GO     := target/parity-go
PARITY_RUST   := target/release/examples
PARITY_SOURCE := $(shell git ls-files '*.asm')
PARITY_CC     := $(if $(wildcard $(CLIB_OUT)/go65.lib),$(CC65_DIR))
PARITY_MP3    := $(wildcard internal/sound/testdata/*.mp3 examples/bin/*.mp3)

.PHONY: parity-build parity-cpu parity-host parity-sound parity-machine parity-session parity-runs parity-features
parity: parity-build ## Compare the Rust packages with the Go ones
	@$(MAKE) --no-print-directory -j7 parity-cpu parity-host parity-sound parity-machine parity-session parity-runs parity-features

parity-build:
	@mkdir -p $(PARITY_GO)
	@$(GO) build -o $(PARITY_GO)/ ./internal/parity/cputrace ./internal/parity/hosttrace ./internal/parity/soundtrace \
		./internal/parity/machinetrace ./internal/parity/sessiontrace ./internal/parity/featuretrace ./internal/parity/runs ./cmd/go65
	@$(CARGO) build --quiet --locked --release --workspace --examples --bins

parity-cpu:
	@if [ ! -f "$(FUNCTIONAL_ROM)" ]; then \
		printf '$(C_YELLOW)$(ICON_INFO)$(C_RESET)  parity without the functional test (make functional-rom fetches it)\n'; \
	fi
	@PARITY_WORK=target/parity/cpu scripts/parity.sh $(PARITY_GO)/cputrace $(PARITY_RUST)/cputrace \
		$(if $(wildcard $(FUNCTIONAL_ROM)),-rom "$(FUNCTIONAL_ROM)")

parity-host:
	@PARITY_WORK=target/parity/host scripts/parity.sh $(PARITY_GO)/hosttrace $(PARITY_RUST)/hosttrace \
		-cases internal/parity/hosttrace/sources.txt $(PARITY_SOURCE)

# Decoded MP3 samples may differ by a little, so files hold them.
PARITY_PCM := target/parity/sound/pcm
parity-sound:
	@PARITY_WORK=target/parity/sound scripts/parity.sh $(PARITY_GO)/soundtrace $(PARITY_RUST)/soundtrace $(PARITY_MP3)
	@mkdir -p $(PARITY_PCM)/go $(PARITY_PCM)/rust
	@$(PARITY_GO)/soundtrace -pcm $(PARITY_PCM)/go $(PARITY_MP3)
	@$(PARITY_RUST)/soundtrace -pcm $(PARITY_PCM)/rust $(PARITY_MP3)
	@$(PARITY_GO)/soundtrace -compare $(PARITY_PCM)/go,$(PARITY_PCM)/rust $(PARITY_MP3)

parity-machine:
	@PARITY_WORK=target/parity/machine scripts/parity.sh $(PARITY_GO)/machinetrace $(PARITY_RUST)/machinetrace \
		-names include/kernal.asm -mp3 internal/sound/testdata/mono44100.mp3 $(wildcard examples/*.asm)

parity-session:
	@PARITY_WORK=target/parity/session scripts/parity.sh $(PARITY_GO)/sessiontrace $(PARITY_RUST)/sessiontrace \
		$(if $(PARITY_CC),-cc "$(PARITY_CC)") examples
	@if [ -n "$(PARITY_CC)" ]; then \
		scripts/shared-cache.sh $(PARITY_GO)/sessiontrace $(PARITY_RUST)/sessiontrace "$(PARITY_CC)" examples/hello.c; \
	else \
		printf '$(C_YELLOW)$(ICON_INFO)$(C_RESET)  parity without C programs (make clib builds cc65)\n'; \
	fi

parity-runs:
	@$(PARITY_GO)/runs $(if $(PARITY_CC),-cc "$(PARITY_CC)") $(PARITY_GO)/go65 target/release/go65

parity-features:
	@PARITY_WORK=target/parity/features scripts/parity.sh $(PARITY_GO)/featuretrace $(PARITY_RUST)/featuretrace \
		$(wildcard features/*.feature)

# The parts run at once; cargo makes those that share a build wait. Their
# output stays in target/gate until the next run.
RUST_PARTS := rust-format rust-clippy rust-cover rust-examples rust-features rust-scripts parity
RUST_LOGS  := target/gate
.PHONY: $(RUST_PARTS)

rust: clib ## Format-check, clippy, tests with 90% line coverage, features, and parity for Rust
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_TEST)  Rust checks (≥$(COVER_FLOOR)%% lines)$(C_RESET)\n'
	@mkdir -p $(RUST_LOGS); \
	pids=""; \
	trap 'kill $$pids 2>/dev/null; exit 130' INT TERM; \
	set --; \
	for part in $(RUST_PARTS); do \
		$(MAKE) --no-print-directory "$$part" >"$(RUST_LOGS)/$$part.log" 2>&1 & \
		pids="$$pids $$!"; \
		set -- "$$@" "$$!:$$part"; \
	done; \
	fail=0; \
	for job in "$$@"; do \
		IFS=: read -r pid part <<<"$$job"; \
		if wait "$$pid"; then \
			printf '$(C_GREEN)$(ICON_OK)$(C_RESET)  %s\n' "$$part"; \
		else \
			cat "$(RUST_LOGS)/$$part.log"; \
			printf '$(C_RED)$(ICON_FAIL)$(C_RESET)  %s failed\n' "$$part"; \
			fail=1; \
		fi; \
	done; \
	grep -h 'parity' "$(RUST_LOGS)/parity.log"; \
	grep -oE '(features|c-testsuite): [0-9].*' "$(RUST_LOGS)/rust-features.log"; \
	exit "$$fail"

rust-format:
	@$(CARGO) fmt --all --check

rust-clippy:
	@$(CARGO) clippy --quiet --locked --workspace --all-targets -- -D warnings

rust-cover: # each test in a process of its own, which is ten times as fast
	@host="$$($(CARGO) -vV | sed -n 's/^host: //p' | tr 'a-z-' 'A-Z_')"; \
	env "CARGO_TARGET_$${host}_RUNNER=$(CURDIR)/scripts/each-test.sh" \
		$(CARGO) llvm-cov --quiet --locked --workspace --exclude go65-examples --exclude go65-features --fail-under-lines $(COVER_FLOOR)

rust-examples: # they test C and 6502 code, for minutes if not optimized
	@$(CARGO) test --quiet --locked --release --package go65-examples

rust-features: # with the c-testsuite if it has been fetched (ADR 0141)
	@$(CARGO) test --quiet --locked --release --package go65-features -- --nocapture

rust-scripts:
	@$(GO) test -count=1 ./scripts ./internal/parity/... # the cache does not see the shell scripts change

rust-functional: functional-rom ## Run the Rust processor against the functional test, and compare it with Go
	@FUNCTIONAL_TEST_REQUIRED=1 $(CARGO) test --locked --release --package go65-cpu --test functional
	@$(MAKE) --no-print-directory parity

C_TESTSUITE_SHA := 5c7275656d751de0e68b2d340a95b5681858ed07
C_TESTSUITE_DIR := features/testdata/c-testsuite
C_TESTSUITE_URL := https://github.com/c-testsuite/c-testsuite/archive/$(C_TESTSUITE_SHA).tar.gz

c-testsuite-fetch: ## Fetch the c-testsuite C tests at a pinned commit (ISC and LGPL tests, not committed)
	@rm -rf $(C_TESTSUITE_DIR)
	@mkdir -p $(C_TESTSUITE_DIR)
	@curl -fsSL $(C_TESTSUITE_URL) | tar xz -C $(C_TESTSUITE_DIR) --strip-components=1
	@printf '$(C_GREEN)$(ICON_OK)$(C_RESET)  Fetched c-testsuite $(C_TESTSUITE_SHA) into $(C_TESTSUITE_DIR)\n'

c-testsuite: clib c-testsuite-fetch ## Compile the c-testsuite C89 tests with mcc and compare their output (ADR 0092)
	@C_TESTSUITE_REQUIRED=1 $(GO) test ./features -run TestCTestSuite -v -timeout 30m

rust-c-testsuite: clib c-testsuite-fetch ## Run the c-testsuite C89 tests on the Rust host (ADR 0141)
	@C_TESTSUITE_REQUIRED=1 $(CARGO) test --quiet --locked --release --package go65-features --test c_testsuite -- --nocapture

run: clib ## Boot the OS shell with examples/ mounted as / (go65 -root examples)
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_RUN)  go run ./cmd/go65 -root examples$(C_RESET)\n'
	@$(GO) run ./cmd/go65 -root examples < /dev/tty

lorem: ## Run examples/lorem.asm
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_RUN)  go run ./cmd/go65 examples/lorem.asm$(C_RESET)\n'
	@$(GO) run ./cmd/go65 examples/lorem.asm

scroll: ## Run examples/scroll.asm
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_RUN)  go run ./cmd/go65 examples/scroll.asm$(C_RESET)\n'
	@$(GO) run ./cmd/go65 examples/scroll.asm

rscroll: ## Run examples/rscroll.asm
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_RUN)  go run ./cmd/go65 examples/rscroll.asm$(C_RESET)\n'
	@$(GO) run ./cmd/go65 examples/rscroll.asm

hello: ## Run examples/hello-world.asm
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_RUN)  go run ./cmd/go65 examples/hello-world.asm$(C_RESET)\n'
	@$(GO) run ./cmd/go65 examples/hello-world.asm

wheel: ## Run examples/wheel.asm (palette spectrum until a key)
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_RUN)  go run ./cmd/go65 examples/wheel.asm$(C_RESET)\n'
	@$(GO) run ./cmd/go65 examples/wheel.asm

life: ## Run examples/life.asm (Gosper gun until a key)
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_RUN)  go run ./cmd/go65 examples/life.asm$(C_RESET)\n'
	@$(GO) run ./cmd/go65 examples/life.asm

mandel: ## Run examples/mandel.asm (Mandelbrot on aux 8 bpp)
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_RUN)  go run ./cmd/go65 examples/mandel.asm$(C_RESET)\n'
	@$(GO) run ./cmd/go65 examples/mandel.asm

orbits: ## Run examples/orbits.asm (Sun, Earth–Neptune and Voyager 2 on aux 8 bpp)
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_RUN)  go run ./cmd/go65 examples/orbits.asm$(C_RESET)\n'
	@$(GO) run ./cmd/go65 examples/orbits.asm

dots: ## Run examples/dots.asm (8 bpp aux HPLOT)
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_RUN)  go run ./cmd/go65 examples/dots.asm$(C_RESET)\n'
	@$(GO) run ./cmd/go65 examples/dots.asm

shapes: ## Run examples/shapes.asm (filled and outlined hires shapes)
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_RUN)  go run ./cmd/go65 examples/shapes.asm$(C_RESET)\n'
	@$(GO) run ./cmd/go65 examples/shapes.asm

sprites: ## Run examples/sprites.asm (sprites over a hires background)
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_RUN)  go run ./cmd/go65 examples/sprites.asm$(C_RESET)\n'
	@$(GO) run ./cmd/go65 examples/sprites.asm

spin: ## Run examples/spin.asm (a ship that turns as it flies)
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_RUN)  go run ./cmd/go65 examples/spin.asm$(C_RESET)\n'
	@$(GO) run ./cmd/go65 examples/spin.asm

ttt: ## Run examples/ttt.asm (keys 1–9)
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_RUN)  go run ./cmd/go65 examples/ttt.asm$(C_RESET)\n'
	@$(GO) run ./cmd/go65 examples/ttt.asm

check: test lint bdd ## Run tests, lint, and Godog
	@printf '$(C_GREEN)$(ICON_OK)$(C_RESET)  all checks passed\n'
