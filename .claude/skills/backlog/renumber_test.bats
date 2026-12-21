#!/usr/bin/env bats

setup() {
  SCRIPT="$BATS_TEST_DIRNAME/renumber.sh"
  TMPFILE="$BATS_TEST_TMPDIR/backlog.md"
}

@test "renumbers gapped items sequentially from 1" {
  cat > "$TMPFILE" << 'EOF'
# Backlog

1. **A.** First
2. **B.** Second
5. **C.** Third
9. **D.** Fourth
EOF
  run bash "$SCRIPT" "$TMPFILE"
  [ "$status" -eq 0 ]
  [[ "$output" == *"Renumbered 4 items"* ]]
  run cat "$TMPFILE"
  [[ "$output" == *"1. **A.**"* ]]
  [[ "$output" == *"2. **B.**"* ]]
  [[ "$output" == *"3. **C.**"* ]]
  [[ "$output" == *"4. **D.**"* ]]
}

@test "updates item N cross-references" {
  cat > "$TMPFILE" << 'EOF'
# Backlog

1. **A.** First
5. **B.** Depends on item 1.
10. **C.** See item 5.
EOF
  bash "$SCRIPT" "$TMPFILE"
  result=$(cat "$TMPFILE")
  [[ "$result" == *"3. **C.** See item 2."* ]]
  [[ "$result" == *"2. **B.** Depends on item 1."* ]]
}

@test "updates images (N) cross-references" {
  cat > "$TMPFILE" << 'EOF'
# Backlog

1. **A.** First
7. **B.** See images (1)
EOF
  bash "$SCRIPT" "$TMPFILE"
  result=$(cat "$TMPFILE")
  [[ "$result" == *"images (1)"* ]]

  cat > "$TMPFILE" << 'EOF'
# Backlog

1. **A.** First
7. **B.** Second
10. **C.** See images (7)
EOF
  bash "$SCRIPT" "$TMPFILE"
  result=$(cat "$TMPFILE")
  [[ "$result" == *"images (2)"* ]]
}

@test "updates items (N–M) range cross-references with en-dash" {
  cat > "$TMPFILE" << 'EOF'
# Backlog

1. **A.** First
5. **B.** Second
8. **C.** Third
10. **D.** See items (5–8)
EOF
  bash "$SCRIPT" "$TMPFILE"
  result=$(cat "$TMPFILE")
  [[ "$result" == *"items (2–3)"* ]]
}

@test "updates devices (N–M) range cross-references" {
  cat > "$TMPFILE" << 'EOF'
# Backlog

1. **A.** First
11. **B.** Second
15. **C.** Third
17. **D.** See devices (11–15)
EOF
  bash "$SCRIPT" "$TMPFILE"
  result=$(cat "$TMPFILE")
  [[ "$result" == *"devices (2–3)"* ]]
}

@test "already-sequential file is unchanged" {
  cat > "$TMPFILE" << 'EOF'
# Backlog

1. **A.** First
2. **B.** Depends on item 1.
3. **C.** Third
EOF
  cp "$TMPFILE" "$BATS_TEST_TMPDIR/expected.md"
  bash "$SCRIPT" "$TMPFILE"
  diff "$TMPFILE" "$BATS_TEST_TMPDIR/expected.md"
}

@test "preserves non-list content" {
  cat > "$TMPFILE" << 'EOF'
# Backlog

Intro paragraph.

5. **A.** First
10. **B.** Second

Footer text.
EOF
  bash "$SCRIPT" "$TMPFILE"
  result=$(cat "$TMPFILE")
  [[ "$result" == *"Intro paragraph."* ]]
  [[ "$result" == *"Footer text."* ]]
  [[ "$result" == *"1. **A.**"* ]]
  [[ "$result" == *"2. **B.**"* ]]
}

@test "exits with error when file is missing" {
  run bash "$SCRIPT" "$BATS_TEST_TMPDIR/nonexistent.md"
  [ "$status" -eq 1 ]
  [[ "$output" == *"not found"* ]]
}

@test "handles single item" {
  cat > "$TMPFILE" << 'EOF'
# Backlog

7. **Only.** The sole item.
EOF
  bash "$SCRIPT" "$TMPFILE"
  result=$(cat "$TMPFILE")
  [[ "$result" == *"1. **Only.**"* ]]
}

@test "unmapped reference numbers pass through unchanged" {
  cat > "$TMPFILE" << 'EOF'
# Backlog

1. **A.** See item 99.
2. **B.** Second
EOF
  bash "$SCRIPT" "$TMPFILE"
  result=$(cat "$TMPFILE")
  [[ "$result" == *"item 99"* ]]
}
