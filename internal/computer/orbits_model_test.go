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

// Planet indexes: Earth, Mars, then the four flyby planets.
const (
	plEarth = iota
	plMars
	plJupiter
	plSaturn
	plUranus
	plNeptune
	nPlanets
	nFly = 4 // Jupiter .. Neptune
)

// orbitsConsts are the numbers the model needs, read from orbits.asm.
type orbitsConsts struct {
	sin              [66]uint16
	kgrav            uint32
	x0, y0, vx0, vy0 int32
	pl               [nFly]planetData // Jupiter, Saturn, Uranus, Neptune
	gate             int
	sunX, sunY       int
	stepE            uint32           // Earth's step, 1/65536 orbit; also the mission clock step
	ph               [nPlanets]uint32 // 24-bit phases, 2^24 per orbit
	steps            [nPlanets]uint32
	radii            [nPlanets]int
	vscale           int
}

// planetData is one pdata record.
type planetData struct {
	a, v, soi uint32 // radius 1/2^24 AU, speed 1/2^32 AU/frame, SOI² 1/65536 AU²
	tc, ts    int32  // flyby turn cos and sin, 1/32768
	grad      int    // orbit radius, 1/256 AU
}

// loadOrbitsEquates reads the layout and start phases. The step tables come
// from loadOrbitsConsts, since the fit derives them.
func loadOrbitsEquates(t testing.TB) (orbitsConsts, orbitsSource) {
	t.Helper()
	src := readOrbitsSource(t)
	var c orbitsConsts
	c.sunX, c.sunY = src.e(t, "CXLO"), src.e(t, "CYVAL")
	c.gate = src.e(t, "GATE")
	c.vscale = src.e(t, "VSCALE")
	c.stepE = uint32(src.e(t, "STEPL") | src.e(t, "STEPH")<<8)
	f, l, h, off := src.tables["phf0"], src.tables["phl0"], src.tables["phh0"], src.tables["poff"]
	if len(f) != nPlanets || len(l) != nPlanets || len(h) != nPlanets || len(off) != nPlanets {
		t.Fatalf("planet tables have %d %d %d %d bytes", len(f), len(l), len(h), len(off))
	}
	for i := 0; i < nPlanets; i++ {
		c.ph[i] = uint32(f[i]) | uint32(l[i])<<8 | uint32(h[i])<<16
		c.radii[i] = int(off[i])
	}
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
	g, d := src.tables["gradt"], src.tables["pdata"]
	if len(g) != 2*nFly || len(d) != 16*nFly {
		t.Fatalf("gradt %d bytes, pdata %d bytes", len(g), len(d))
	}
	for k := 0; k < nFly; k++ {
		o := 16 * k
		c.pl[k] = planetData{
			a: le32at(t, d, o), v: le32at(t, d, o+4), soi: le32at(t, d, o+8),
			tc: int32(int16(le32at(t, d, o+12))), ts: int32(int16(le32at(t, d, o+12) >> 16)),
			grad: int(g[2*k]) | int(g[2*k+1])<<8,
		}
	}
	f, l, h := src.tables["stepf"], src.tables["stepl"], src.tables["steph"]
	if len(f) != nPlanets || len(l) != nPlanets || len(h) != nPlanets {
		t.Fatalf("step tables have %d %d %d bytes", len(f), len(l), len(h))
	}
	for i := 0; i < nPlanets; i++ {
		c.steps[i] = uint32(f[i]) | uint32(l[i])<<8 | uint32(h[i])<<16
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
	c            *orbitsConsts
	frame        int
	clock        uint32 // mission clock, 1/65536 year
	ph           [nPlanets]uint32
	x, y, vx, vy int32
	gx, gy       int32
	r2, r        uint32
	frozen       bool
	prev         [nFly]uint32
	done         [nFly]bool
	turn         [nFly]int // frame of each turn, or -1
	noTurn       [nFly]bool
	posX, posY   int
	off          bool
}

func newOrbitsModel(c *orbitsConsts) *orbitsModel {
	m := &orbitsModel{c: c, ph: c.ph, x: c.x0, y: c.y0, vx: c.vx0, vy: c.vy0}
	for k := range m.prev {
		m.prev[k] = math.MaxUint32
		m.turn[k] = -1
	}
	m.geom()
	m.display()
	return m
}

// angle is planet i's 16-bit angle, the high bits of its phase.
func (m *orbitsModel) angle(i int) uint16 { return uint16(m.ph[i] >> 8) }

// planetPx is planet i's pixel.
func (m *orbitsModel) planetPx(i int) (int, int) {
	a := m.angle(i)
	r := int32(m.c.radii[i])
	// The view is turned a quarter clockwise: offset (dx, dy) shows as (-dy, dx).
	return m.c.sunX - int(smulr(r, m.c.sin16(a), 0x40)), m.c.sunY + int(smulr(r, m.c.cos16(a), 0x40))
}

// planetPos is flyby planet i's (plJupiter..plNeptune) position in 1/2^24 AU.
func (m *orbitsModel) planetPos(i int) (int32, int32) {
	a := m.angle(i)
	ar := int32(m.c.pl[i-plJupiter].a)
	return smul15(ar, m.c.cos16(a)), smul15(ar, m.c.sin16(a))
}

func (m *orbitsModel) planetVel(i int) (int32, int32) {
	a := m.angle(i)
	vp := int32(m.c.pl[i-plJupiter].v)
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

// flyby is the closest-approach check for flyby planet k (0 Jupiter).
func (m *orbitsModel) flyby(k int) {
	if m.done[k] {
		return
	}
	i := k + plJupiter
	p := m.c.pl[k]
	if d := int(m.r) - p.grad; d >= m.c.gate || -d >= m.c.gate {
		m.prev[k] = math.MaxUint32
		return
	}
	px, py := m.planetPos(i)
	dx, dy := absI32((m.x-px)>>16), absI32((m.y-py)>>16)
	d2 := dx*dx + dy*dy
	if d2 >= p.soi {
		m.prev[k] = math.MaxUint32
		return
	}
	if d2 > m.prev[k] {
		m.done[k] = true
		if m.noTurn[k] {
			return
		}
		pvx, pvy := m.planetVel(i)
		ux, uy := m.vx-pvx, m.vy-pvy
		nx := smul15(ux, p.tc) - smul15(uy, p.ts)
		ny := smul15(ux, p.ts) + smul15(uy, p.tc)
		m.vx, m.vy = nx+pvx, ny+pvy
		m.turn[k] = m.frame
		return
	}
	m.prev[k] = d2
}

func (m *orbitsModel) display() {
	m.off = true
	s := isqrt32(m.r << 8)
	if s == 0 {
		return
	}
	k := int32(m.c.vscale)
	px := int32((absI32(m.gx)*uint32(k) + s/2) / s)
	py := int32((absI32(m.gy)*uint32(k) + s/2) / s)
	if m.gx < 0 {
		px = -px
	}
	if m.gy < 0 {
		py = -py
	}
	m.posX, m.posY = m.c.sunX-int(py), m.c.sunY+int(px)
	m.off = m.posX < 0 || m.posX > 319 || m.posY < 0 || m.posY > 199
}

// step advances one frame, as the 6502's step routine does.
func (m *orbitsModel) step() {
	for i := range m.ph {
		m.ph[i] = (m.ph[i] + m.c.steps[i]) & 0xffffff
	}
	m.clock += m.c.stepE
	m.frame++
	if !m.frozen {
		m.vx += m.accel(m.gx, m.r)
		m.vy += m.accel(m.gy, m.r)
		m.x += m.vx >> 8
		m.y += m.vy >> 8
		for k := 0; k < nFly; k++ {
			m.flyby(k)
		}
		m.geom()
	}
	m.display()
}

func (m *orbitsModel) years() float64 { return float64(m.clock) / 65536 }

// distAU is Voyager's distance to flyby planet i in AU.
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

// TestOrbitsFit solves the launch velocity and the four flyby turns and
// prints the generated table block for examples/orbits.asm. Run it with
// ORBITS_FIT=1.
func TestOrbitsFit(t *testing.T) {
	if os.Getenv("ORBITS_FIT") == "" {
		t.Skip("set ORBITS_FIT=1 to refit the Voyager constants")
	}
	c, _ := loadOrbitsEquates(t)
	fitOrbits(t, &c)
}

const (
	auKm    = 1.495978707e8
	yearSec = 365.25 * 86400
)

// giant holds one flyby planet's real numbers.
type giant struct {
	name       string
	a, ratio   float64 // orbit radius AU, mass / Sun's mass
	period     float64 // Earth years
	mu, radius float64 // km³/s², km
	real       float64 // years from launch to the real encounter
}

var giants = [nFly]giant{
	{"Jupiter", 5.2026, 9.5479e-4, 11.862, 1.26686534e8, 71492, 1.8837},
	{"Saturn", 9.5371, 2.8588e-4, 29.457, 3.7931187e7, 60268, 4.0164},
	{"Uranus", 19.1913, 4.3662e-5, 84.011, 5.793939e6, 25559, 8.4298},
	{"Neptune", 30.0690, 5.1514e-5, 164.79, 6.836529e6, 24764, 12.0137},
}

// marsYears is Mars's period in Earth years.
const marsYears = 1.8808

// deriveOrbits fills every constant that does not depend on the fit.
func deriveOrbits(c *orbitsConsts) {
	dt := float64(c.stepE) / 65536
	c.kgrav = uint32(math.Round(4 * math.Pi * math.Pi * dt * dt * math.Exp2(44)))
	for i := range c.sin {
		j := min(i, 64)
		c.sin[i] = uint16(math.Round(32767 * math.Sin(float64(j)*math.Pi/128)))
	}
	fpy := 65536 / float64(c.stepE)
	c.steps[plEarth] = c.stepE << 8
	c.steps[plMars] = uint32(math.Round(math.Exp2(24) / (marsYears * fpy)))
	for k, g := range giants {
		c.steps[plJupiter+k] = uint32(math.Round(math.Exp2(24) / (g.period * fpy)))
		r := g.a * math.Pow(g.ratio, 0.4) * 256 // sphere of influence, 1/256 AU
		c.pl[k].a = uint32(math.Round(g.a * (1 << 24)))
		// Speed from the model's own angular rate, per frame, 1/2^32 AU.
		c.pl[k].v = uint32(math.Round(g.a * 2 * math.Pi * float64(c.steps[plJupiter+k]) / (1 << 24) * math.Exp2(32)))
		c.pl[k].soi = uint32(math.Round(r * r))
		c.pl[k].grad = int(math.Round(g.a * 256))
		c.pl[k].tc, c.pl[k].ts = 32767, 0
	}
	ea := uint16(c.ph[plEarth] >> 8)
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
	frameAt := func(y float64) int { return int(math.Round(y * fpy)) }
	// run flies the model to frame n with the turns of the planets in off
	// disabled.
	run := func(n int, off [nFly]bool) *orbitsModel {
		m := newOrbitsModel(c)
		m.noTurn = off
		for m.frame < n {
			m.step()
		}
		return m
	}
	allOff := [nFly]bool{true, true, true, true}
	// Newton on the launch velocity so Voyager is at Jupiter at frame fj.
	aim := func(fj int) bool {
		for iter := 0; iter < 30; iter++ {
			m := run(fj, allOff)
			px, py := m.planetPos(plJupiter)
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
				m2 := run(fj, allOff)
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
	// Launch guess: a multiple of Earth's orbital velocity, along it.
	ea := uint16(c.ph[plEarth] >> 8)
	fj := frameAt(giants[0].real)
	aimed := false
	for mult := 1.4; mult < 1.9 && !aimed; mult += 0.02 {
		v := 2 * math.Pi * mult / fpy * math.Exp2(32)
		c.vx0 = int32(-v * float64(c.sin16(ea)) / 32767)
		c.vy0 = int32(v * float64(c.cos16(ea)) / 32767)
		aimed = aim(fj)
	}
	if !aimed {
		t.Fatalf("launch aim at frame %d did not converge", fj)
	}
	var degs [nFly]float64
	for k := 0; k < nFly; k++ {
		g := giants[k]
		// The state when the turn of planet k happens, to bound the turn.
		off := allOff
		for j := 0; j < k; j++ {
			off[j] = false
		}
		m := run(frameAt(g.real+0.1), off)
		if m.turn[k] < 0 && m.done[k] == false {
			t.Fatalf("%s: no closest approach by %.2f yr", g.name, g.real+0.1)
		}
		_ = m
		m = newOrbitsModel(c)
		m.noTurn = off
		for !m.done[k] && m.frame < frameAt(g.real+0.5) {
			m.step()
		}
		vinf := m.relSpeedAUyr(plJupiter + k)
		dMax := deflection(vinf, g.radius, g.mu)
		dMin := deflection(vinf, 20*g.radius, g.mu)
		best, bestMiss, bestT := 0.0, math.Inf(1), 0.0
		if k == nFly-1 {
			// Neptune: leave at 3.2 AU/yr in-plane.
			bestMiss = math.Inf(1)
			for _, sign := range []float64{1, -1} {
				for d := dMin; d <= dMax; d += 0.05 * math.Pi / 180 {
					c.pl[k].tc, c.pl[k].ts = setTurn(sign * d)
					e := math.Abs(run(frameAt(12.5), allOff2(off, k)).speedAUyr() - 3.2)
					if e < bestMiss {
						best, bestMiss = sign*d, e
					}
				}
			}
			c.pl[k].tc, c.pl[k].ts = setTurn(best)
			degs[k] = best * 180 / math.Pi
			t.Logf("%s: turn %.2f° (range %.1f..%.1f°), speed error %.3f AU/yr", g.name, degs[k], dMin*180/math.Pi, dMax*180/math.Pi, bestMiss)
			continue
		}
		next := giants[k+1]
		lo, hi := frameAt(next.real-0.05), frameAt(next.real+0.05)
		for _, sign := range []float64{1, -1} {
			for d := dMin; d <= dMax; d += 0.05 * math.Pi / 180 {
				c.pl[k].tc, c.pl[k].ts = setTurn(sign * d)
				mm := newOrbitsModel(c)
				mm.noTurn = allOff2(off, k)
				miss, mt := math.Inf(1), 0.0
				for mm.frame < hi {
					mm.step()
					if mm.frame >= lo {
						if ds := mm.distAU(plJupiter + k + 1); ds < miss {
							miss, mt = ds, float64(mm.frame)/fpy
						}
					}
				}
				if miss < bestMiss {
					best, bestMiss, bestT = sign*d, miss, mt
				}
			}
		}
		c.pl[k].tc, c.pl[k].ts = setTurn(best)
		degs[k] = best * 180 / math.Pi
		t.Logf("%s: turn %.2f° (range %.1f..%.1f°); misses %s by %.4f AU at %.3f yr", g.name, degs[k], dMin*180/math.Pi, dMax*180/math.Pi, next.name, bestMiss, bestT)
	}
	m := run(frameAt(12.5), [nFly]bool{})
	t.Logf("speed at 12.5 yr %.2f AU/yr; turns %v", m.speedAUyr(), degs)
	fmt.Print(orbitsConstBlock(c))
}

// allOff2 disables every turn after planet k (planet k's own turn stays on).
func allOff2(off [nFly]bool, k int) [nFly]bool {
	for j := k + 1; j < nFly; j++ {
		off[j] = true
	}
	for j := 0; j <= k; j++ {
		off[j] = false
	}
	return off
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
	b.WriteString("; ---- Generated by TestOrbitsFit (ORBITS_FIT=1) ----------------------------\n")
	w := func(label, comment, bytes string) {
		fmt.Fprintf(&b, "; %s\n%s:\n  .byte %s\n", comment, label, bytes)
	}
	w("kgrav", "Sun's pull: GM·dt²·2^44, so kgrav / R2 is in 1/2^28 AU/frame²", le32s(c.kgrav))
	w("vinit", "Voyager x, y (1/2^24 AU) at Earth on 1977-08-20; vx, vy (1/2^32 AU per\n; frame) fitted", le32s(uint32(c.x0), uint32(c.y0))+"\n  .byte "+le32s(uint32(c.vx0), uint32(c.vy0)))
	var grad []string
	for _, p := range c.pl {
		grad = append(grad, fmt.Sprintf("$%02X, $%02X", byte(p.grad), byte(p.grad>>8)))
	}
	w("gradt", "Jupiter, Saturn, Uranus, Neptune orbit radius, 1/256 AU", strings.Join(grad, ", "))
	var recs []string
	for _, p := range c.pl {
		recs = append(recs, le32s(p.a, p.v)+"\n  .byte "+le32s(p.soi, turnBytes(p.tc, p.ts)))
	}
	w("pdata", "per flyby planet: orbit radius (1/2^24 AU), speed (1/2^32 AU/frame), sphere of\n; influence² (1/65536 AU²), flyby turn cos, sin (1/32768)", strings.Join(recs, "\n  .byte "))
	for _, st := range []struct {
		label string
		shift uint
	}{{"stepf", 0}, {"stepl", 8}, {"steph", 16}} {
		var parts []string
		for _, v := range c.steps {
			parts = append(parts, fmt.Sprintf("$%02X", byte(v>>st.shift)))
		}
		w(st.label, "Phase step per frame (2^24 per orbit), byte "+st.label[4:]+": Earth, Mars, Jupiter ..", strings.Join(parts, ", "))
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
