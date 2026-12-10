# sixtyfiveohtwo — Node + Go 6502 simulator
# Run `make` or `make help` for targets.

SHELL := /bin/bash
.DEFAULT_GOAL := help

COVER_FLOOR := 90
GO          ?= go
GOFMT       ?= gofmt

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

.PHONY: help test-go lint-go fmt-go run lorem scroll rscroll hello ttt test-node test-bdd lint-js audit check

help: ## Show available targets
	@printf '\n$(C_BOLD)$(ICON_HELP)  sixtyfiveohtwo$(C_RESET)  $(C_DIM)make <target>$(C_RESET)\n\n'
	@awk 'BEGIN {FS = ":.*##"} \
		/^[a-zA-Z0-9_-]+:.*##/ { \
			printf "  $(C_CYAN)%-12s$(C_RESET) %s\n", $$1, $$2 \
		}' $(MAKEFILE_LIST)
	@printf '\n'

test-go: ## Run Go unit tests with 90% statement coverage
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_TEST)  Go tests (≥$(COVER_FLOOR)%% statements)$(C_RESET)\n'
	@fail=0; \
	tmpdir="$${TMPDIR:-/tmp}"; \
	tmpdir="$${tmpdir%/}"; \
	for spec in \
		"./internal/cpu ./internal/cpu/..." \
		"./internal/computer ./internal/computer" \
		"./internal/assemble ./internal/assemble" \
		"./internal/load ./internal/load" \
		"./cmd/go65 ./cmd/go65"; do \
		set -- $$spec; \
		pkg=$$1; coverpkg=$$2; \
		safe=$$(printf '%s' "$$pkg" | tr '/.' '__'); \
		profile="$$tmpdir/go65-cover-$$safe.out"; \
		printf '$(C_DIM)    %s$(C_RESET)\n' "$$pkg"; \
		if $(GO) test "$$pkg" -coverpkg="$$coverpkg" -covermode=atomic -coverprofile="$$profile"; then \
			if out=$$(printf '%s\n' "$$COVER_PY" | python3 - "$$profile" "$(COVER_FLOOR)"); then \
				printf '$(C_GREEN)$(ICON_OK)$(C_RESET)  %s %s\n' "$$pkg" "$$out"; \
			else \
				printf '$(C_RED)$(ICON_FAIL)$(C_RESET)  %s %s\n' "$$pkg" "$$out"; \
				fail=1; \
			fi; \
		else \
			printf '$(C_RED)$(ICON_FAIL)$(C_RESET)  %s tests failed\n' "$$pkg"; \
			fail=1; \
		fi; \
	done; \
	if [ "$$fail" -ne 0 ]; then \
		printf '$(C_RED)$(ICON_FAIL)$(C_RESET)  Go tests or coverage failed\n'; \
		exit 1; \
	fi; \
	printf '$(C_GREEN)$(ICON_OK)$(C_RESET)  Go tests passed\n'

lint-go: ## Format-check, go vet, and golangci-lint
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
	@if [ -x .bin/golangci-lint ]; then \
		lintbin=".bin/golangci-lint"; \
	elif command -v golangci-lint >/dev/null 2>&1; then \
		lintbin="golangci-lint"; \
	else \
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
	if printf '%s\n' "$$out" | grep -q 'export data version'; then \
		printf '%s\n' "$$out"; \
		printf '$(C_YELLOW)$(ICON_INFO)$(C_RESET)  golangci-lint typecheck cannot import Go 1.27 stdlib; gofmt and go vet passed\n'; \
		exit 0; \
	fi; \
	printf '%s\n' "$$out"; \
	printf '$(C_RED)$(ICON_FAIL)$(C_RESET)  golangci-lint failed\n'; \
	exit "$$status"

fmt-go: ## Write gofmt across the module
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_FMT)  gofmt -w$(C_RESET)\n'
	@$(GOFMT) -w .
	@printf '$(C_GREEN)$(ICON_OK)$(C_RESET)  formatted\n'

run: ## Run the Go monitor (cmd/go65)
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_RUN)  go run ./cmd/go65$(C_RESET)\n'
	@$(GO) run ./cmd/go65 < /dev/tty

lorem: ## Run examples/lorem.asm (Go text page)
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_RUN)  go run ./examples lorem$(C_RESET)\n'
	@$(GO) run ./examples lorem

scroll: ## Run examples/scroll.asm (Go, BRK frames)
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_RUN)  go run ./examples scroll$(C_RESET)\n'
	@$(GO) run ./examples scroll

rscroll: ## Run examples/rscroll.asm (Go, BRK frames)
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_RUN)  go run ./examples rscroll$(C_RESET)\n'
	@$(GO) run ./examples rscroll

hello: ## Run examples/hello.asm (Go, BRK frames)
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_RUN)  go run ./examples hello$(C_RESET)\n'
	@$(GO) run ./examples hello

ttt: ## Run examples/ttt.asm (Go, keys 1–9)
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_RUN)  go run ./examples ttt$(C_RESET)\n'
	@$(GO) run ./examples ttt < /dev/tty

test-node: ## Run Node unit tests with coverage
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_TEST)  npm test$(C_RESET)\n'
	@npm test
	@printf '$(C_GREEN)$(ICON_OK)$(C_RESET)  Node unit tests passed\n'

test-bdd: ## Run Cucumber scenarios
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_TEST)  npm run test:bdd$(C_RESET)\n'
	@npm run test:bdd
	@printf '$(C_GREEN)$(ICON_OK)$(C_RESET)  BDD passed\n'

lint-js: ## Run JSLint
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)$(ICON_LINT)  npm run lint$(C_RESET)\n'
	@npm run lint
	@printf '$(C_GREEN)$(ICON_OK)$(C_RESET)  JSLint passed\n'

audit: ## Run npm audit
	@printf '$(C_CYAN)$(ICON_GO)$(C_RESET)  $(C_BOLD)npm audit$(C_RESET)\n'
	@npm audit
	@printf '$(C_GREEN)$(ICON_OK)$(C_RESET)  audit passed\n'

check: test-node lint-js test-bdd audit test-go lint-go ## Run Node and Go checks
	@printf '$(C_GREEN)$(ICON_OK)$(C_RESET)  all checks passed\n'
