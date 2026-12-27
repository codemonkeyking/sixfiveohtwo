# sixfiveohtwo — a 6502 simulator
# Run `make` or `make help` for targets.

SHELL := /bin/bash
.DEFAULT_GOAL := help

COVER_FLOOR := 90
CARGO       ?= cargo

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

.PHONY: help cc65 clib test lint fmt bdd check dmg functional functional-rom c-testsuite c-testsuite-fetch run $(EXAMPLES)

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
export SIX_CC65 ?= $(CC65_DIR)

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

CLIB_SRC := $(wildcard lib/six/*.s lib/six/*.c)
CLIB_OUT := $(CC65_DIR)/six

clib: cc65 ## Build the C runtime of six into tools/cc65/six (six.lib, six.cfg, six.h, sixsys.h)
	@set -e; \
	bin="$(CC65_DIR)/bin"; out="$(CLIB_OUT)"; obj="$$out/obj"; \
	mkdir -p "$$obj" "$$out/include"; \
	for src in $(CLIB_SRC); do \
		base=$$(basename "$$src"); \
		"$$bin/cl65" -t none -O -I include -c -o "$$obj/$${base%.*}.o" "$$src"; \
	done; \
	cp "$(CC65_DIR)/share/cc65/lib/none.lib" "$$out/six.lib.tmp"; \
	"$$bin/ar65" a "$$out/six.lib.tmp" "$$obj"/*.o; \
	mv "$$out/six.lib.tmp" "$$out/six.lib"; \
	cp lib/six/six.cfg "$$out/six.cfg"; \
	cp include/six.h include/sixsys.h "$$out/include/"; \
	printf '$(C_GREEN)$(ICON_OK)$(C_RESET)  C runtime of six in tools/cc65/six\n'

# The parts of a gate run at once; cargo makes those that share a build wait.
# Their output stays in target/gate until the next run.
TEST_PARTS := test-cover test-examples
LINT_PARTS := lint-format lint-clippy
BDD_PARTS  := bdd-features
GATE_LOGS  := target/gate
.PHONY: $(TEST_PARTS) $(LINT_PARTS) $(BDD_PARTS)

define AT_ONCE
@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_TEST)  make $@$(C_RESET)\n'
@mkdir -p $(GATE_LOGS); \
pids=""; \
trap 'kill $$pids 2>/dev/null; exit 130' INT TERM; \
set --; \
for part in $(1); do \
	$(MAKE) --no-print-directory "$$part" >"$(GATE_LOGS)/$$part.log" 2>&1 & \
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
		cat "$$log"; \
		printf '$(C_RED)$(ICON_FAIL)$(C_RESET)  %s failed\n' "$$part"; \
		fail=1; \
	fi; \
done; \
exit "$$fail"
endef

test: clib ## Run the tests with 90% line coverage, and those of the C examples
	$(call AT_ONCE,$(TEST_PARTS))

lint: ## Check the format, and run clippy
	$(call AT_ONCE,$(LINT_PARTS))

bdd: clib ## Run the Gherkin features, and the c-testsuite if it has been fetched
	$(call AT_ONCE,$(BDD_PARTS))

check: clib ## Run test, lint and bdd at once
	$(call AT_ONCE,$(LINT_PARTS) $(TEST_PARTS) $(BDD_PARTS))

fmt: ## Format the code
	@$(CARGO) fmt --all

lint-format:
	@$(CARGO) fmt --all --check

lint-clippy:
	@$(CARGO) clippy --quiet --locked --workspace --all-targets -- -D warnings

test-cover: # each test in a process of its own, which is ten times as fast
	@host="$$($(CARGO) -vV | sed -n 's/^host: //p' | tr 'a-z-' 'A-Z_')"; \
	env "CARGO_TARGET_$${host}_RUNNER=$(CURDIR)/scripts/each-test.sh" \
		$(CARGO) llvm-cov --quiet --locked --workspace --exclude six-bundle --exclude six-examples --exclude six-features --fail-under-lines $(COVER_FLOOR)

test-examples: # they test C and 6502 code, for minutes if not optimized
	@$(CARGO) test --quiet --locked --release --package six-examples --package six-bundle

bdd-features: # FEATURES=text runs the scenarios whose file and name hold the text (ADR 0141)
	@$(CARGO) test --quiet --locked --release --package six-features -- --nocapture

FUNCTIONAL_ROM     := crates/cpu/testdata/6502_functional_test.bin
FUNCTIONAL_ROM_URL := https://raw.githubusercontent.com/Klaus2m5/6502_65C02_functional_tests/master/bin_files/6502_functional_test.bin

functional-rom: ## Fetch Klaus Dormann's 6502 functional test ROM (GPLv3, not committed)
	@mkdir -p $(dir $(FUNCTIONAL_ROM))
	@curl -fsSL --retry 5 -o $(FUNCTIONAL_ROM) $(FUNCTIONAL_ROM_URL)
	@printf '$(C_GREEN)$(ICON_OK)$(C_RESET)  Fetched $(FUNCTIONAL_ROM)\n'

functional: functional-rom ## Run the CPU against Klaus Dormann's functional test
	@FUNCTIONAL_TEST_REQUIRED=1 $(CARGO) test --locked --release --package six-cpu --test functional

C_TESTSUITE_SHA := 5c7275656d751de0e68b2d340a95b5681858ed07
C_TESTSUITE_DIR := features/testdata/c-testsuite
C_TESTSUITE_URL := https://github.com/c-testsuite/c-testsuite/archive/$(C_TESTSUITE_SHA).tar.gz

c-testsuite-fetch: ## Fetch the c-testsuite C tests at a pinned commit (ISC and LGPL tests, not committed)
	@rm -rf $(C_TESTSUITE_DIR)
	@mkdir -p $(C_TESTSUITE_DIR)
	@curl -fsSL $(C_TESTSUITE_URL) | tar xz -C $(C_TESTSUITE_DIR) --strip-components=1
	@printf '$(C_GREEN)$(ICON_OK)$(C_RESET)  Fetched c-testsuite $(C_TESTSUITE_SHA) into $(C_TESTSUITE_DIR)\n'

c-testsuite: clib c-testsuite-fetch ## Compile the c-testsuite C89 tests with mcc and compare their output (ADR 0092)
	@C_TESTSUITE_REQUIRED=1 $(CARGO) test --quiet --locked --release --package six-features --test c_testsuite -- --nocapture

SIX := $(CARGO) run --quiet --locked --release --package six --

run: clib ## Boot the OS shell with examples/ mounted as / (six -root examples)
	@$(SIX) -root examples < /dev/tty

dmg: clib ## Build the macOS app and its disk image into target/dmg (ADR 0150)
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
