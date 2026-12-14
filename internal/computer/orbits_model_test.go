package computer_test

// A Go reference model of examples/orbits.asm's integer physics. It mirrors
// the 6502 arithmetic bit for bit, so tests can compare the two frame by
// frame and the fitting test can search launch constants quickly.

import (
	"bufio"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"
	"testing"
)

const orbitsPath = "../../examples/orbits.asm"

// orbitsSource holds the equates and labeled .byte tables of orbits.asm.
type orbitsSource struct {
	equ    map[string]int
	tables map[string][]byte
}

func readOrbitsSource(t testing.TB) orbitsSource {
	t.Helper()
	f, err := os.Open(filepath.Clean(orbitsPath))
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = f.Close() }()
	src := orbitsSource{equ: map[string]int{}, tables: map[string][]byte{}}
	equRe := regexp.MustCompile(`^(\w+)\s*=\s*(\$?[0-9A-Fa-f]+)\b`)
	labelRe := regexp.MustCompile(`^(\w+):\s*$`)
	byteRe := regexp.MustCompile(`^\s+\.byte\s+(.+)$`)
	label := ""
	sc := bufio.NewScanner(f)
	for sc.Scan() {
		line := sc.Text()
		if i := strings.Index(line, ";"); i >= 0 {
			line = line[:i]
		}
		if m := equRe.FindStringSubmatch(line); m != nil {
			src.equ[m[1]] = parseAsmNumber(t, m[2])
			label = ""
			continue
		}
		if m := labelRe.FindStringSubmatch(line); m != nil {
			label = m[1]
			continue
		}
		if m := byteRe.FindStringSubmatch(line); m != nil && label != "" {
			for _, part := range strings.Split(m[1], ",") {
				src.tables[label] = append(src.tables[label], byte(parseAsmNumber(t, strings.TrimSpace(part))))
			}
			continue
		}
		if strings.TrimSpace(line) != "" {
			label = ""
		}
	}
	return src
}

func parseAsmNumber(t testing.TB, s string) int {
	t.Helper()
	base := 10
	if strings.HasPrefix(s, "$") {
		base, s = 16, s[1:]
	}
	v, err := strconv.ParseInt(s, base, 64)
	if err != nil {
		t.Fatalf("number %q: %v", s, err)
	}
	return int(v)
}

func (s orbitsSource) e(t testing.TB, name string) int {
	t.Helper()
	v, ok := s.equ[name]
	if !ok {
		t.Fatalf("no equate %s", name)
	}
	return v
}

// orbitsConsts are the numbers the model needs, read from orbits.asm.
type orbitsConsts struct {
	sin                 [66]uint16
	kgrav               uint32
	x0, y0, vx0, vy0    int32
	pl                  [2]planetData // Jupiter, Saturn
	gate                int
	sunX, sunY          int
	stepE, stepJ, stepS uint32 // per frame; J and S in 1/2^24 orbit
	ph                  [6]uint32
	steps               [6]uint32
	radii               [6]int
}

// planetData is one jdata/sdata record.
type planetData struct {
	a, v, soi uint32 // radius 1/2^24 AU, speed 1/2^32 AU/frame, SOI² 1/2^32 AU²
	tc, ts    int32  // flyby turn cos and sin, 1/32768
	grad      int    // orbit radius, 1/256 AU
}

// loadOrbitsEquates reads the layout, steps and phases.
func loadOrbitsEquates(t testing.TB) (orbitsConsts, orbitsSource) {
	t.Helper()
	src := readOrbitsSource(t)
	var c orbitsConsts
	c.sunX, c.sunY = src.e(t, "CXLO"), src.e(t, "CYVAL")
	c.gate = src.e(t, "GATE")
	c.stepE = uint32(src.e(t, "STEPL") | src.e(t, "STEPH")<<8)
	c.stepJ = uint32(src.e(t, "STEPJ")<<8 | src.e(t, "STEPJF"))
	c.stepS = uint32(src.e(t, "SSTEP")<<8 | src.e(t, "SSTEPF"))
	// Mercury, Venus, Earth, Mars as 16-bit phases; Jupiter, Saturn 24-bit.
	c.ph = [6]uint32{
		uint32(src.e(t, "HPHLO") | src.e(t, "HPHHI")<<8),
		uint32(src.e(t, "VPHLO") | src.e(t, "VPHHI")<<8),
		uint32(src.e(t, "EPHLO") | src.e(t, "EPHHI")<<8),
		uint32(src.e(t, "MPHLO") | src.e(t, "MPHHI")<<8),
		uint32(src.e(t, "JPHLO")|src.e(t, "JPHHI")<<8) << 8,
		uint32(src.e(t, "SPHLO")|src.e(t, "SPHHI")<<8) << 8,
	}
	c.steps = [6]uint32{
		uint32(src.e(t, "HSTEPL") | src.e(t, "HSTEPH")<<8),
		uint32(src.e(t, "VSTEPL") | src.e(t, "VSTEPH")<<8),
		c.stepE,
		uint32(src.e(t, "MSTEPL") | src.e(t, "MSTEPH")<<8),
		c.stepJ, c.stepS,
	}
	c.radii = [6]int{src.e(t, "HOFF"), src.e(t, "VOFF"), src.e(t, "EOFF"), src.e(t, "MOFF"), src.e(t, "JOFF"), src.e(t, "SATOFF")}
	return c, src
}

func loadOrbitsConsts(t testing.TB) orbitsConsts {
	t.Helper()
	c, src := loadOrbitsEquates(t)
	tab := src.tables["sin16t"]
	if len(tab) != 132 {
		t.Fatalf("sin16t has %d bytes", len(tab))
	}
	for i := range c.sin {
		c.sin[i] = uint16(tab[2*i]) | uint16(tab[2*i+1])<<8
	}
	c.kgrav = le32at(t, src.tables["kgrav"], 0)
	vi := src.tables["vinit"]
	c.x0, c.y0 = int32(le32at(t, vi, 0)), int32(le32at(t, vi, 4))
	c.vx0, c.vy0 = int32(le32at(t, vi, 8)), int32(le32at(t, vi, 12))
	g := src.tables["gradt"]
	for k, name := range []string{"jdata", "sdata"} {
		d := src.tables[name]
		c.pl[k] = planetData{
			a: le32at(t, d, 0), v: le32at(t, d, 4), soi: le32at(t, d, 8),
			tc: int32(int16(le32at(t, d, 12))), ts: int32(int16(le32at(t, d, 12) >> 16)),
			grad: int(le32at(t, g, 0)>>(16*k)) & 0xffff,
		}
	}
	return c
}

func le32at(t testing.TB, b []byte, off int) uint32 {
	t.Helper()
	if len(b) < off+4 {
		t.Fatalf("table too short: %d bytes", len(b))
	}
	return uint32(b[off]) | uint32(b[off+1])<<8 | uint32(b[off+2])<<16 | uint32(b[off+3])<<24
}

func absI32(v int32) uint32 {
	if v < 0 {
		return uint32(-int64(v))
	}
	return uint32(v)
}

// sin16 is the 6502's interpolated sine: 16-bit angle, result ±32767.
func (c *orbitsConsts) sin16(a uint16) int32 {
	pos := a & 0x3fff
	if a&0x4000 != 0 {
		pos = 0x4000 - pos
	}
	i, f := pos>>8, uint32(pos&0xff)
	t0, t1 := c.sin[i], c.sin[i+1]
	s := int32(t0) + int32((uint32(t1-t0)*f)>>8)
	if a&0x8000 != 0 {
		s = -s
	}
	return s
}

func (c *orbitsConsts) cos16(a uint16) int32 { return c.sin16(a + 0x4000) }

// smul15 is sign(a·s) · (|a|·|s| >> 15).
func smul15(a, s int32) int32 { return smulr(a, s, 0) }

// smulr is smul15 plus round·256 before the shift ($40 rounds to nearest).
func smulr(a, s int32, round uint64) int32 {
	m := int32((uint64(absI32(a))*uint64(absI32(s)) + round<<8) >> 15)
	if (a < 0) != (s < 0) {
		return -m
	}
	return m
}

func isqrt32(n uint32) uint32 {
	r := uint32(math.Sqrt(float64(n)))
	for r*r > n {
		r--
	}
	for (r+1)*(r+1) <= n {
		r++
	}
	return r
}

// orbitsModel is one run's state.
type orbitsModel struct {
	c                *orbitsConsts
	frame            int
	clock            uint32 // mission clock, 1/65536 year
	ph               [6]uint32
	x, y, vx, vy     int32
	gx, gy           int32
	r2, r            uint32
	frozen           bool
	prevJ, prevS     uint32
	doneJ, doneS     bool
	turnJ, turnS     int // frame of each turn, or -1
	posX, posY       int
	off              bool
	noTurnJ, noTurnS bool
}

func newOrbitsModel(c *orbitsConsts) *orbitsModel {
	m := &orbitsModel{c: c, ph: c.ph, x: c.x0, y: c.y0, vx: c.vx0, vy: c.vy0,
		prevJ: math.MaxUint32, prevS: math.MaxUint32, turnJ: -1, turnS: -1}
	m.geom()
	m.display()
	return m
}

func (m *orbitsModel) angle(i int) uint16 {
	if i >= 4 {
		return uint16(m.ph[i] >> 8)
	}
	return uint16(m.ph[i])
}

// planetPx is planet i's pixel.
func (m *orbitsModel) planetPx(i int) (int, int) {
	a := m.angle(i)
	r := int32(m.c.radii[i])
	return m.c.sunX + int(smulr(r, m.c.cos16(a), 0x40)), m.c.sunY + int(smulr(r, m.c.sin16(a), 0x40))
}

// planetPos is planet i's (4 Jupiter, 5 Saturn) position in 1/2^24 AU.
func (m *orbitsModel) planetPos(i int) (int32, int32) {
	a := m.angle(i)
	ar := int32(m.c.pl[i-4].a)
	return smul15(ar, m.c.cos16(a)), smul15(ar, m.c.sin16(a))
}

func (m *orbitsModel) planetVel(i int) (int32, int32) {
	a := m.angle(i)
	vp := int32(m.c.pl[i-4].v)
	return -smul15(vp, m.c.sin16(a)), smul15(vp, m.c.cos16(a))
}

func (m *orbitsModel) geom() {
	m.gx, m.gy = m.x>>16, m.y>>16
	ax, ay := absI32(m.gx), absI32(m.gy)
	m.r2 = ax*ax + ay*ay
	m.r = isqrt32(m.r2)
	if m.r >= 25600 {
		m.frozen = true
	}
}

func (m *orbitsModel) accel(g int32, r uint32) int32 {
	gg := m.c.kgrav / m.r2
	if gg > 0xffff {
		gg = 0xffff
	}
	u := (absI32(g) << 15) / r
	a := int32((gg * u) >> 11)
	if g < 0 {
		return a
	}
	return -a
}

func (m *orbitsModel) flyby(i int) {
	done, prev := &m.doneJ, &m.prevJ
	p := m.c.pl[i-4]
	if i == 5 {
		done, prev = &m.doneS, &m.prevS
	}
	if *done {
		return
	}
	if d := int(m.r) - p.grad; d >= m.c.gate || -d >= m.c.gate {
		*prev = math.MaxUint32
		return
	}
	px, py := m.planetPos(i)
	dx, dy := absI32((m.x-px)>>16), absI32((m.y-py)>>16)
	d2 := dx*dx + dy*dy
	if d2 >= p.soi {
		*prev = math.MaxUint32
		return
	}
	if d2 > *prev {
		*done = true
		if (i == 4 && m.noTurnJ) || (i == 5 && m.noTurnS) {
			return
		}
		pvx, pvy := m.planetVel(i)
		ux, uy := m.vx-pvx, m.vy-pvy
		nx := smul15(ux, p.tc) - smul15(uy, p.ts)
		ny := smul15(ux, p.ts) + smul15(uy, p.tc)
		m.vx, m.vy = nx+pvx, ny+pvy
		if i == 4 {
			m.turnJ = m.frame
		} else {
			m.turnS = m.frame
		}
		return
	}
	*prev = d2
}

func (m *orbitsModel) display() {
	m.off = true
	s := isqrt32(m.r << 8)
	if s == 0 {
		return
	}
	px := int32((absI32(m.gx) * 31) / s)
	py := int32((absI32(m.gy) * 31) / s)
	if m.gx < 0 {
		px = -px
	}
	if m.gy < 0 {
		py = -py
	}
	m.posX, m.posY = m.c.sunX+int(px), m.c.sunY+int(py)
	m.off = m.posX < 0 || m.posX > 319 || m.posY < 0 || m.posY > 199
}

// step advances one frame, as the 6502's step routine does.
func (m *orbitsModel) step() {
	for i := range m.ph {
		m.ph[i] += m.c.steps[i]
		if i >= 4 {
			m.ph[i] &= 0xffffff
		} else {
			m.ph[i] &= 0xffff
		}
	}
	m.clock += m.c.stepE
	m.frame++
	if !m.frozen {
		m.vx += m.accel(m.gx, m.r)
		m.vy += m.accel(m.gy, m.r)
		m.x += m.vx >> 8
		m.y += m.vy >> 8
		m.flyby(4)
		m.flyby(5)
		m.geom()
	}
	m.display()
}

func (m *orbitsModel) years() float64 { return float64(m.clock) / 65536 }

// distAU is Voyager's distance to planet i in AU.
func (m *orbitsModel) distAU(i int) float64 {
	px, py := m.planetPos(i)
	return math.Hypot(float64(m.x-px), float64(m.y-py)) / (1 << 24)
}

// speedAUyr is Voyager's heliocentric speed in AU per year.
func (m *orbitsModel) speedAUyr() float64 {
	perFrame := math.Hypot(float64(m.vx), float64(m.vy)) / (1 << 32)
	return perFrame * 65536 / float64(m.c.stepE)
}

func (m *orbitsModel) relSpeedAUyr(i int) float64 {
	pvx, pvy := m.planetVel(i)
	perFrame := math.Hypot(float64(m.vx-pvx), float64(m.vy-pvy)) / (1 << 32)
	return perFrame * 65536 / float64(m.c.stepE)
}

// TestOrbitsFit solves the launch velocity and Jupiter turn and prints the
// generated table block for examples/orbits.asm. Run it with ORBITS_FIT=1.
func TestOrbitsFit(t *testing.T) {
	if os.Getenv("ORBITS_FIT") == "" {
		t.Skip("set ORBITS_FIT=1 to refit the Voyager constants")
	}
	c, _ := loadOrbitsEquates(t)
	fitOrbits(t, &c)
}

const (
	auKm      = 1.495978707e8
	muJupiter = 1.26686534e8 // km³/s²
	muSaturn  = 3.7931187e7
	rJupiter  = 71492.0 // km
	rSaturn   = 60268.0
	yearSec   = 365.25 * 86400
)

// deriveOrbits fills every constant that does not depend on the fit.
func deriveOrbits(c *orbitsConsts) {
	dt := float64(c.stepE) / 65536
	c.kgrav = uint32(math.Round(4 * math.Pi * math.Pi * dt * dt * math.Exp2(44)))
	for i := range c.sin {
		j := min(i, 64)
		c.sin[i] = uint16(math.Round(32767 * math.Sin(float64(j)*math.Pi/128)))
	}
	set := func(k int, a, massRatio float64, step uint32) {
		r := a * math.Pow(massRatio, 0.4) * 65536
		c.pl[k].a = uint32(math.Round(a * (1 << 24)))
		// Speed from the model's own angular rate, per frame, 1/2^32 AU.
		c.pl[k].v = uint32(math.Round(a * 2 * math.Pi * float64(step) / (1 << 24) * math.Exp2(32)))
		c.pl[k].soi = uint32(math.Round(r * r))
		c.pl[k].grad = int(math.Round(a * 256))
	}
	set(0, 5.2026, 9.5479e-4, c.stepJ)
	set(1, 9.5371, 2.8588e-4, c.stepS)
	ea := uint16(c.ph[2])
	c.x0 = smul15(1<<24, c.cos16(ea))
	c.y0 = smul15(1<<24, c.sin16(ea))
}

func setTurn(rad float64) (int32, int32) {
	return int32(math.Round(32767 * math.Cos(rad))), int32(math.Round(32767 * math.Sin(rad)))
}

// deflection is the hyperbolic turn 2·asin(1/e) for a pass at rp km with
// relative speed vinf AU/yr.
func deflection(vinfAUyr, rp, mu float64) float64 {
	v := vinfAUyr * auKm / yearSec
	return 2 * math.Asin(1/(1+rp*v*v/mu))
}

func fitOrbits(t *testing.T, c *orbitsConsts) {
	deriveOrbits(c)
	fpy := 65536 / float64(c.stepE) // frames per year
	jLo, jHi := int(math.Ceil(1.46*fpy)), int(math.Floor(1.54*fpy))
	run := func(n int, noJ, noS bool) *orbitsModel {
		m := newOrbitsModel(c)
		m.noTurnJ, m.noTurnS = noJ, noS
		for m.frame < n {
			m.step()
		}
		return m
	}
	// Newton on the launch velocity so Voyager is at Jupiter at frame fj.
	aim := func(fj int) bool {
		for iter := 0; iter < 30; iter++ {
			m := run(fj, true, true)
			px, py := m.planetPos(4)
			ex, ey := float64(px-m.x), float64(py-m.y)
			if math.Hypot(ex, ey) < 1<<12 {
				return true
			}
			const h = 1 << 16
			var jac [2][2]float64
			for k := 0; k < 2; k++ {
				sx, sy := c.vx0, c.vy0
				if k == 0 {
					c.vx0 += h
				} else {
					c.vy0 += h
				}
				m2 := run(fj, true, true)
				c.vx0, c.vy0 = sx, sy
				jac[0][k] = float64(m2.x-m.x) / h
				jac[1][k] = float64(m2.y-m.y) / h
			}
			det := jac[0][0]*jac[1][1] - jac[0][1]*jac[1][0]
			if det == 0 {
				return false
			}
			c.vx0 += int32(math.Round((ex*jac[1][1] - ey*jac[0][1]) / det))
			c.vy0 += int32(math.Round((jac[0][0]*ey - jac[1][0]*ex) / det))
		}
		return false
	}
	// Launch guess: 1.4 times Earth's orbital velocity, along it.
	ea := uint16(c.ph[2])
	v := 2 * math.Pi * 1.4 / fpy * math.Exp2(32)
	c.vx0 = int32(-v * float64(c.sin16(ea)) / 32767)
	c.vy0 = int32(v * float64(c.cos16(ea)) / 32767)
	type best struct {
		score    float64
		miss, tS float64
		fj       int
		vx0, vy0 int32
		tc, ts   int32
		deg      float64
	}
	b := best{score: math.Inf(1)}
	sLo, sHi := 3.11*fpy, 3.29*fpy
	for fj := jLo; fj <= jHi; fj++ {
		if !aim(fj) {
			t.Logf("frame %d: launch aim did not converge", fj)
			continue
		}
		vinf := run(fj, true, true).relSpeedAUyr(4)
		dMax := deflection(vinf, rJupiter, muJupiter)
		dMin := deflection(vinf, 20*rJupiter, muJupiter)
		for _, sign := range []float64{1, -1} {
			for d := dMin; d <= dMax; d += 0.1 * math.Pi / 180 {
				c.pl[0].tc, c.pl[0].ts = setTurn(sign * d)
				m := newOrbitsModel(c)
				m.noTurnS = true
				minS, minF := math.Inf(1), 0
				for float64(m.frame) < sHi+5 {
					m.step()
					if ds := m.distAU(5); ds < minS {
						minS, minF = ds, m.frame
					}
				}
				if float64(minF) < sLo || float64(minF) > sHi {
					continue
				}
				// A hit on Saturn first, then dates nearest the real ones.
				score := float64(fj)/fpy - 1.495
				score = math.Abs(score)/0.05 + math.Abs(float64(minF)/fpy-3.187)/0.1
				if minS > 0.01 {
					score += 100 + minS
				}
				if score < b.score {
					b = best{score: score, miss: minS, tS: float64(minF) / fpy, fj: fj, vx0: c.vx0, vy0: c.vy0,
						tc: c.pl[0].tc, ts: c.pl[0].ts, deg: sign * d * 180 / math.Pi}
				}
			}
		}
	}
	if math.IsInf(b.score, 1) {
		t.Fatal("no trajectory reaches Saturn in its window")
	}
	c.vx0, c.vy0, c.pl[0].tc, c.pl[0].ts = b.vx0, b.vy0, b.tc, b.ts
	// Saturn's turn: in 2D only the in-ecliptic part of Voyager 1's turn
	// shows (Titan's pass threw it 35° north), so fit the turn to the
	// in-plane outbound speed, 3.6 AU/yr, within the deflections of a pass
	// 1-20 Saturn radii out.
	vinfS := run(int(b.tS*fpy), false, true).relSpeedAUyr(5)
	dMax := deflection(vinfS, rSaturn, muSaturn)
	dMin := deflection(vinfS, 20*rSaturn, muSaturn)
	bestSpeed, sDeg := math.Inf(1), 0.0
	var sc, ss int32
	for _, sign := range []float64{1, -1} {
		for d := dMin; d <= dMax; d += 0.1 * math.Pi / 180 {
			c.pl[1].tc, c.pl[1].ts = setTurn(sign * d)
			if e := math.Abs(run(int(3.5*fpy), false, false).speedAUyr() - 3.6); e < bestSpeed {
				bestSpeed, sc, ss, sDeg = e, c.pl[1].tc, c.pl[1].ts, sign*d*180/math.Pi
			}
		}
	}
	c.pl[1].tc, c.pl[1].ts = sc, ss
	m := run(int(3.5*fpy), false, false)
	t.Logf("Jupiter at frame %d (%.3f yr); Saturn miss %.4f AU at %.3f yr; turns J %.1f° S %.1f°; speed at 3.5 yr %.2f AU/yr",
		b.fj, float64(b.fj)/fpy, b.miss, b.tS, b.deg, sDeg, m.speedAUyr())
	fmt.Print(orbitsConstBlock(c))
}

func le32s(vs ...uint32) string {
	var parts []string
	for _, v := range vs {
		parts = append(parts, fmt.Sprintf("$%02X, $%02X, $%02X, $%02X", byte(v), byte(v>>8), byte(v>>16), byte(v>>24)))
	}
	return strings.Join(parts, ", ")
}

func turnBytes(tc, ts int32) uint32 { return uint32(uint16(int16(tc))) | uint32(uint16(int16(ts)))<<16 }

// orbitsConstBlock is the generated table section at the end of orbits.asm.
func orbitsConstBlock(c *orbitsConsts) string {
	var b strings.Builder
	b.WriteString("\n; ---- Generated by TestOrbitsFit (ORBITS_FIT=1) ----------------------------\n")
	w := func(label, comment, bytes string) {
		fmt.Fprintf(&b, "; %s\n%s:\n  .byte %s\n", comment, label, bytes)
	}
	w("kgrav", "Sun's pull: GM·dt²·2^44, so kgrav / R2 is in 1/2^28 AU/frame²", le32s(c.kgrav))
	w("vinit", "Voyager x, y (1/2^24 AU) at Earth on 1977-09-05; vx, vy (1/2^32 AU per\n; frame) fitted", le32s(uint32(c.x0), uint32(c.y0))+"\n  .byte "+le32s(uint32(c.vx0), uint32(c.vy0)))
	w("gradt", "Jupiter and Saturn orbit radius, 1/256 AU", fmt.Sprintf("$%02X, $%02X, $%02X, $%02X",
		byte(c.pl[0].grad), byte(c.pl[0].grad>>8), byte(c.pl[1].grad), byte(c.pl[1].grad>>8)))
	for k, name := range []string{"jdata", "sdata"} {
		p := c.pl[k]
		w(name, "orbit radius (1/2^24 AU), speed (1/2^32 AU/frame), sphere of influence²\n; (1/2^32 AU²), flyby turn cos, sin (1/32768)", le32s(p.a, p.v)+"\n  .byte "+le32s(p.soi, turnBytes(p.tc, p.ts)))
	}
	b.WriteString("; Quarter-wave sine, 32767·sin(i·π/128), i = 0-64, last entry repeated.\nsin16t:\n")
	for i := 0; i < 66; i += 6 {
		var parts []string
		for j := i; j < min(i+6, 66); j++ {
			parts = append(parts, fmt.Sprintf("$%02X, $%02X", byte(c.sin[j]), byte(c.sin[j]>>8)))
		}
		fmt.Fprintf(&b, "  .byte %s\n", strings.Join(parts, ", "))
	}
	return b.String()
}

// orbitsState reads Voyager's 6502 state: position, velocity, pixel.
func orbitsState(mem *[65536]byte) (x, y, vx, vy int32, px, py int, off bool) {
	r32 := func(a int) int32 {
		return int32(uint32(mem[a]) | uint32(mem[a+1])<<8 | uint32(mem[a+2])<<16 | uint32(mem[a+3])<<24)
	}
	return r32(0xb0), r32(0xb4), r32(0xb8), r32(0xbc),
		int(mem[0x5e]) | int(mem[0x5f])<<8, int(mem[0x60]), mem[0x79] != 0
}
