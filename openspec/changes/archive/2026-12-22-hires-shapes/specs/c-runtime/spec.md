# Spec Delta

## ADDED Requirements

### Requirement: C can draw shapes
`include/go65.h` MUST declare `k_oval`, `k_rect`, `k_frect`, `k_poly(pts, n, color)` and `k_fpoly(pts, n, color)`, and define `k_circle` and `k_disc`, which take one radius. Points MUST be an array of `int` pairs, X then Y. `k_fpoly` MUST supply its own work area and return 0 when done and `0xFF` when refused.

#### Scenario: Filled triangle
- **WHEN** a C program calls `k_fpoly` with three points around (100, 100)
- **THEN** it returns 0 and pixel (100, 100) holds the color

#### Scenario: Too many points
- **WHEN** a C program calls `k_fpoly` with 17 points
- **THEN** it returns `0xFF` and the page is unchanged

#### Scenario: Circle
- **WHEN** a C program calls `k_circle(100, 100, 20, 5)`
- **THEN** pixel (120, 100) is 5 and pixel (100, 100) is unchanged
