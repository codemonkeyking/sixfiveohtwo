# sixfiveohtwo — a 6502 simulator
# Run `make` or `make help` for targets.

SHELL := /bin/bash
.DEFAULT_GOAL := help

COVER_FLOOR := 90
CARGO       ?= cargo
# The same version as in .claude/hooks/install-openspec.sh and the workflow.
OPENSPEC_VERSION := 2.3.0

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
ICON_RUN  := 🚀
ICON_HELP := 📖

EXAMPLES := lorem scroll rscroll hello wheel life mandel orbits dots shapes sprites spin paint ttt

.PHONY: help tools library coverage test lint fmt bdd specs check dmg functional functional-rom cmos-cases compare c-testsuite c-testsuite-fetch run debug vscode $(EXAMPLES)

help: ## Show available targets
	@printf '\n$(C_BOLD)$(ICON_HELP)  sixfiveohtwo$(C_RESET)  $(C_DIM)make <target>$(C_RESET)\n\n'
	@awk 'BEGIN {FS = ":.*##"} \
		/^[a-zA-Z0-9_-]+:.*##/ { \
			printf "  $(C_CYAN)%-12s$(C_RESET) %s\n", $$1, $$2 \
		}' $(MAKEFILE_LIST)
	@printf '\n'

tools: ## Build the C tools of examples/bin with themselves, and the ROM image with asm (ADR 0159, ADR 0161)
	@$(CARGO) run --quiet --locked --release --package six-examples --bin six-tools

library: ## Pack the library of mini-C only, to try an edit of it (make tools before a commit)
	@$(CARGO) run --quiet --locked --release --package six-examples --bin six-tools library

# The parts of a gate run at once; cargo makes those that share a build wait.
# Their output stays in target/gate until the next run. With LIVE=1, as in CI, it
# is shown as it comes (ADR 0194).
LIVE       ?= $(CI)
PARTS_test  := test-cover test-examples
PARTS_lint  := lint-format lint-clippy
PARTS_bdd   := bdd-features
PARTS_specs := specs-strict
# What make check runs; the commit hook names fewer (scripts/gates.sh).
CHECKS     := test lint bdd specs
GATE_LOGS  := target/gate
.PHONY: $(PARTS_test) $(PARTS_lint) $(PARTS_bdd) $(PARTS_specs)

define AT_ONCE
@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_TEST)  make $@$(C_RESET)\n'
@[ -n "$(LIVE)" ] || echo '   follow it with: tail -f $(GATE_LOGS)/*.log'
@mkdir -p $(GATE_LOGS); \
show() { if [ -n "$(LIVE)" ]; then tee "$$1"; else cat >"$$1"; fi; }; \
pids=""; \
trap 'kill $$pids 2>/dev/null; exit 130' INT TERM; \
set --; \
for part in $(1); do \
	(set -o pipefail; $(MAKE) --no-print-directory "$$part" 2>&1 | show "$(GATE_LOGS)/$$part.log") & \
	pids="$$pids $$!"; \
	set -- "$$@" "$$!:$$part"; \
done; \
fail=0; \
for job in "$$@"; do \
	IFS=: read -r pid part <<<"$$job"; \
	log="$(GATE_LOGS)/$$part.log"; \
	if wait "$$pid"; then \
		printf '$(C_GREEN)$(ICON_OK)$(C_RESET)  %s\n' "$$part"; \
		grep -oE '(features|c-testsuite): [0-9].*' "$$log" || true; \
	else \
		[ -n "$(LIVE)" ] || cat "$$log"; \
		printf '$(C_RED)$(ICON_FAIL)$(C_RESET)  %s failed\n' "$$part"; \
		fail=1; \
	fi; \
done; \
exit "$$fail"
endef

test: ## Run the tests with 90% line coverage, and those of the C examples
	$(call AT_ONCE,$(PARTS_test))

lint: ## Check the format, and run clippy
	$(call AT_ONCE,$(PARTS_lint))

bdd: ## Run the Gherkin features, and the c-testsuite if it has been fetched
	$(call AT_ONCE,$(PARTS_bdd))

specs: ## Check the specs and open changes with OpenSpec, strictly (ADR 0199)
	$(call AT_ONCE,$(PARTS_specs))

check: ## Run test, lint, bdd and specs at once
	$(call AT_ONCE,$(foreach check,$(CHECKS),$(PARTS_$(check))))

fmt: ## Format the code
	@$(CARGO) fmt --all

lint-format:
	@$(CARGO) fmt --all --check

lint-clippy:
	@$(CARGO) clippy --quiet --locked --workspace --all-targets -- -D warnings

test-cover: # each test in a process of its own, which is ten times as fast
	@host="$$($(CARGO) -vV | sed -n 's/^host: //p' | tr 'a-z-' 'A-Z_')"; \
	env "CARGO_TARGET_$${host}_RUNNER=$(CURDIR)/scripts/each-test.sh" \
		$(CARGO) llvm-cov --quiet --no-fail-fast --locked --workspace --exclude six-bundle --exclude six-compare --exclude six-examples --exclude six-features --fail-under-lines $(COVER_FLOOR)

test-examples: # they test C and 6502 code, for minutes if not optimized
	@$(CARGO) test --locked --release --package six-examples --package six-compare --package six-bundle

bdd-features: # FEATURES=text runs the scenarios whose file and name hold the text (ADR 0141)
	@$(CARGO) test --quiet --locked --release --package six-features -- --nocapture

specs-strict: # --all is the specs and the open changes, not the archive
	@have="$$(openspec --version 2>/dev/null)"; \
	if [ "$$have" != "$(OPENSPEC_VERSION)" ]; then \
		echo "make specs needs openspec $(OPENSPEC_VERSION), and found $${have:-none}:"; \
		echo "  npm install -g @fission-ai/openspec@$(OPENSPEC_VERSION)"; \
		exit 1; \
	fi
	@openspec validate --all --strict --no-interactive

FUNCTIONAL_ROM     := crates/cpu/testdata/6502_functional_test.bin
FUNCTIONAL_ROM_URL := https://raw.githubusercontent.com/Klaus2m5/6502_65C02_functional_tests/master/bin_files/6502_functional_test.bin

CMOS_ROM            := crates/cpu/testdata/65C02_extended_opcodes_test.bin
CMOS_ROM_URL        := https://raw.githubusercontent.com/Klaus2m5/6502_65C02_functional_tests/master/bin_files/65C02_extended_opcodes_test.bin

functional-rom: ## Fetch Klaus Dormann's 6502 and 65C02 functional tests (GPLv3, not committed)
	@mkdir -p $(dir $(FUNCTIONAL_ROM))
	@curl -fsSL --retry 5 -o $(FUNCTIONAL_ROM) $(FUNCTIONAL_ROM_URL)
	@curl -fsSL --retry 5 -o $(CMOS_ROM) $(CMOS_ROM_URL)
	@printf '$(C_GREEN)$(ICON_OK)$(C_RESET)  Fetched $(FUNCTIONAL_ROM) and $(CMOS_ROM)\n'

functional: functional-rom ## Run the CPU against Klaus Dormann's functional tests
	@FUNCTIONAL_TEST_REQUIRED=1 $(CARGO) test --locked --release --package six-cpu --test functional

CMOS_CASES_SHA := 2f6980a2d95757486c7bee24355c360e40e2a224
CMOS_CASES     := crates/cpu/testdata/wdc65c02
CMOS_CASES_URL := https://raw.githubusercontent.com/SingleStepTests/65x02/$(CMOS_CASES_SHA)/wdc65c02/v1

cmos-cases: ## Fetch 10,000 cases for each opcode of the 65C02 (MIT, 1 GB, not committed) and run them
	@mkdir -p $(CMOS_CASES)
	@curl -fsSL --retry 5 --parallel --create-dirs -o "$(CMOS_CASES)/#1#2.json" "$(CMOS_CASES_URL)/{0,1,2,3,4,5,6,7,8,9,a,b,c,d,e,f}{0,1,2,3,4,5,6,7,8,9,a,b,c,d,e,f}.json"
	@CMOS_CASES_REQUIRED=1 $(CARGO) test --locked --release --package six-cpu --test cases -- --nocapture

# An emulator of the 68000 and 68030 by others (MIT), at a pinned commit.
YAC68K_SHA := 7bf618e7a2c1f75abf39ef93003cf240627020b2
YAC68K_URL := https://github.com/j3tm0t0/yac68k/archive/$(YAC68K_SHA).tar.gz
COMPARE    := target/compare
YAC68K     := $(COMPARE)/yac68k-$(YAC68K_SHA)

$(YAC68K):
	@mkdir -p $(COMPARE)
	@curl -fsSL --retry 5 $(YAC68K_URL) | tar -xz -C $(COMPARE)

$(COMPARE)/run: crates/compare/m68k/run.cpp | $(YAC68K)
	@$(CXX) -std=c++17 -O2 -DYAC68K_WITH_68030 -I $(YAC68K)/include -o $@ $< $(YAC68K)/src/m68k.cpp $(YAC68K)/src/m68k_state.cpp

compare: ## Measure the same programs on each processor (docs/processors.md); WRITE=1 records the numbers
	@CXX="$(CXX)" $(CARGO) run --locked --release --quiet --package six-compare -- -tools
	@$(MAKE) --no-print-directory $(COMPARE)/run
	@CXX="$(CXX)" $(CARGO) run --locked --release --quiet --package six-compare $(if $(WRITE),-- -write)

C_TESTSUITE_SHA := 5c7275656d751de0e68b2d340a95b5681858ed07
C_TESTSUITE_DIR := features/testdata/c-testsuite
C_TESTSUITE_URL := https://github.com/c-testsuite/c-testsuite/archive/$(C_TESTSUITE_SHA).tar.gz

c-testsuite-fetch: ## Fetch the c-testsuite C tests at a pinned commit (ISC and LGPL tests, not committed)
	@rm -rf $(C_TESTSUITE_DIR)
	@mkdir -p $(C_TESTSUITE_DIR)
	@curl -fsSL $(C_TESTSUITE_URL) | tar xz -C $(C_TESTSUITE_DIR) --strip-components=1
	@printf '$(C_GREEN)$(ICON_OK)$(C_RESET)  Fetched c-testsuite $(C_TESTSUITE_SHA) into $(C_TESTSUITE_DIR)\n'

c-testsuite: c-testsuite-fetch ## Compile the c-testsuite C89 tests with mcc and compare their output (ADR 0092)
	@C_TESTSUITE_REQUIRED=1 $(CARGO) test --quiet --locked --release --package six-features --test c_testsuite -- --nocapture

SIX := $(CARGO) run --quiet --locked --release --package six --

run: ## Boot the OS shell with examples/ mounted as / (six -root examples)
	@$(SIX) -root examples < /dev/tty

debug: ## The same, for an editor that debugs at port 4711 (ADR 0192)
	@$(SIX) -root examples -debug :4711 < /dev/tty

vscode: ## Link the debugger of editors/vscode into Visual Studio Code
	@mkdir -p ~/.vscode/extensions
	@ln -sfn "$(CURDIR)/editors/vscode" ~/.vscode/extensions/sixfiveohtwo.six-debug-0.1.0
	@echo 'Reload the window of Visual Studio Code to use it.'

tdd: ## Run the tests in C and assembly of examples/test, or T=test/rails_test.c alone (ADR 0183)
	@printf 'tdd $(T)\n' | $(SIX) -headless -root examples | tee /dev/stderr | grep -q ', 0 failed$$'

coverage: ## Which lines of examples/ the tests in C and assembly run, or T=test/rails_test.c alone (ADR 0190)
	@list="$(T)"; [ -n "$$list" ] || list="$$(cd examples && echo test/*_test.*)"; \
	list="$$(for file in $$list; do printf ',examples/%s' "$$file"; done)"; \
	printf 'tdd $(T)\n' | $(SIX) -headless -root examples -coverage "$${list#,}"

dmg: ## Build the macOS app and its disk image into target/dmg (ADR 0150)
	@CARGO="$(CARGO)" scripts/dmg.sh

lorem: ## Run examples/lorem.asm
scroll: ## Run examples/scroll.asm
rscroll: ## Run examples/rscroll.asm
hello: ## Run examples/hello-world.asm
wheel: ## Run examples/wheel.asm (palette spectrum until a key)
life: ## Run examples/life.asm (Gosper gun until a key)
mandel: ## Run examples/mandel.asm (Mandelbrot on aux 8 bpp)
orbits: ## Run examples/orbits.asm (Sun, Earth–Neptune and Voyager 2 on aux 8 bpp)
dots: ## Run examples/dots.asm (8 bpp aux HPLOT)
shapes: ## Run examples/shapes.asm (filled and outlined hires shapes)
sprites: ## Run examples/sprites.asm (sprites over a hires background)
spin: ## Run examples/spin.asm (a ship that turns as it flies)
paint: ## Run examples/paint.asm (draw with the mouse)
ttt: ## Run examples/ttt.asm (keys 1–9)

$(EXAMPLES):
	@$(SIX) examples/$(patsubst hello,hello-world,$@).asm
