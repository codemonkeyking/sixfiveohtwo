package cc_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

// swarmFrame is two ticks of 1/60 s, the time swarm.c gives each frame.
const swarmFrame = 34100

// swarm runs examples/bin/swarm.c a frame at a time. Its things on the screen
// are told apart by palette row: 1 to 4 aliens, 5 the ship, 6 explosions, 7
// the shot and 8 the bombs.
type swarm struct {
	t    *testing.T
	m    *computer.Computer
	done bool
	most uint64 // cycles of the longest frame
	gone int    // frames since the ship was last seen
}

func newSwarm(t *testing.T, image []byte) *swarm {
	t.Helper()
	t.Logf("swarm image %d bytes", len(image))
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	copy(m.CPU.Memory[0x0A00:], image[2:])
	m.CPU.PC = 0x0700
	res := computer.CallFromMemory(m.CPU, 0x0A00, computer.HostedOptions{Limit: 5000000})
	if res.Stop != "brk" {
		t.Fatalf("stop %q at $%04X before the first frame", res.Stop, m.CPU.PC)
	}
	return &swarm{t: t, m: m}
}

// frame gives the program a key, or none for 0, and runs it to its next frame.
func (s *swarm) frame(key byte) {
	s.t.Helper()
	if s.done {
		s.t.Fatal("the program has ended")
	}
	if key != 0 {
		s.m.CPU.Memory[0x27] = key | 0x80
	}
	halted := false
	var from uint64
	for {
		res := computer.RunHosted(s.m.CPU, 0x0700, computer.HostedOptions{Limit: 5000000, Halts: true})
		switch res.Stop {
		case "halt":
			halted, from = true, uint64(s.m.CPU.Cycles)
			continue
		case "brk":
			if halted {
				s.most = max(s.most, uint64(s.m.CPU.Cycles)-from)
			}
		case "rts":
			s.done = true
		default:
			s.t.Fatalf("stop %q at $%04X", res.Stop, s.m.CPU.PC)
		}
		if ship, _ := s.count(5, 5); ship > 0 {
			s.gone = 0
		} else {
			s.gone++
		}
		return
	}
}

// over reports that the game is lost: a ship that is only hit is back sooner.
func (s *swarm) over() bool { return s.gone > 60 }

// count returns how many pixels of page 1 are in palette rows lo to hi, and
// the leftmost column of them.
func (s *swarm) count(lo, hi byte) (n, left int) {
	left = 320
	for i, b := range s.m.Banks[1][:64000] {
		if b>>4 >= lo && b>>4 <= hi {
			n++
			left = min(left, i%320)
		}
	}
	return n, left
}

func (s *swarm) scoreArea() [320 * 12]byte { return [320 * 12]byte(s.m.Banks[1][:320*12]) }

func TestSwarmSteersAndShoots(t *testing.T) {
	t.Parallel()
	bothBuilds(t, swarmSteersAndShoots, "..", "..", "examples", "bin", "swarm.c")
}

func swarmSteersAndShoots(t *testing.T, image []byte) {
	s := newSwarm(t, image)
	if s.m.CPU.Memory[0x28] != 1 {
		t.Fatal("not in bitmap mode")
	}
	s.frame('x') // starts the game
	s.frame(0)
	aliens, _ := s.count(1, 4)
	ship, left := s.count(5, 5)
	if aliens < 1000 || ship == 0 {
		t.Fatalf("%d alien and %d ship pixels", aliens, ship)
	}
	s.frame('a')
	for range 5 {
		s.frame(0)
	}
	if _, now := s.count(5, 5); now >= left {
		t.Errorf("after 'a' the ship is at %d, was at %d", now, left)
	}
	s.frame('s')
	_, still := s.count(5, 5)
	s.frame(0)
	if _, now := s.count(5, 5); now != still {
		t.Errorf("after 's' the ship still moves: %d, was %d", now, still)
	}
	s.frame('d')
	s.frame(0)
	if _, now := s.count(5, 5); now <= still {
		t.Errorf("after 'd' the ship is at %d, was at %d", now, still)
	}

	score := s.scoreArea()
	s.frame(' ')
	if shot, _ := s.count(7, 7); shot == 0 {
		t.Error("no shot after a space")
	}
	hit := false
	for i := 0; i < 200 && !hit; i++ {
		s.frame(' ')
		boom, _ := s.count(6, 6)
		hit = boom > 0 && s.scoreArea() != score
	}
	if !hit {
		t.Error("200 frames of shooting hit nothing")
	}
	if s.most > swarmFrame {
		t.Errorf("a frame took %d cycles, more than the %d there are", s.most, swarmFrame)
	}
	t.Logf("longest frame %d cycles", s.most)
	s.frame('q')
	if !s.done || s.m.CPU.Memory[0x28] != 0 || s.m.CPU.Memory[0x27] != 0 {
		t.Errorf("after q: ended %v, mode %d, key %02X", s.done, s.m.CPU.Memory[0x28], s.m.CPU.Memory[0x27])
	}
}

// TestSwarmKeepsTime checks that every frame of play lasts swarmFrame cycles.
func TestSwarmKeepsTime(t *testing.T) {
	t.Parallel()
	bothBuilds(t, swarmKeepsTime, "..", "..", "examples", "bin", "swarm.c")
}

func swarmKeepsTime(t *testing.T, image []byte) {
	s := newSwarm(t, image)
	s.frame('x')
	for range 5 {
		s.frame(0)
	}
	const frames = 100
	was := s.m.CPU.Cycles
	for range frames {
		s.frame(' ')
	}
	each := int(s.m.CPU.Cycles-was) / frames
	t.Logf("%d cycles a frame, longest work %d", each, s.most)
	if each < swarmFrame-500 || each > swarmFrame+500 {
		t.Errorf("a frame lasts %d cycles, want about %d", each, swarmFrame)
	}
}

// TestSwarmEndsAndStartsAgain leaves the ship alone until the game is lost.
func TestSwarmEndsAndStartsAgain(t *testing.T) {
	t.Parallel()
	bothBuilds(t, swarmEndsAndStartsAgain, "..", "..", "examples", "bin", "swarm.c")
}

func swarmEndsAndStartsAgain(t *testing.T, image []byte) {
	s := newSwarm(t, image)
	s.frame('x')
	for i := 0; i < 6000 && !s.over(); i++ {
		s.frame(0)
	}
	if !s.over() {
		t.Fatal("the game never ends")
	}
	if s.most > swarmFrame {
		t.Errorf("a frame took %d cycles, more than the %d there are", s.most, swarmFrame)
	}
	s.frame(0)
	if ship, _ := s.count(5, 5); ship != 0 {
		t.Error("the ship is back without a key")
	}
	s.frame(0x0d)
	s.frame(0)
	if ship, _ := s.count(5, 5); ship == 0 {
		t.Error("Return does not start a new game")
	}
	s.frame(0x1b)
	if !s.done {
		t.Error("Esc does not end the program")
	}
	if on := cpu.Load(s.m.CPU, 0x0900) | cpu.Load(s.m.CPU, 0x0890); on&1 != 0 {
		t.Error("the sound or the timer is still on")
	}
}

// TestSwarmClearsAWave shoots everything: a cleared wave brings a new one.
func TestSwarmClearsAWave(t *testing.T) {
	t.Parallel()
	bothBuilds(t, swarmClearsAWave, "..", "..", "examples", "bin", "swarm.c")
}

func swarmClearsAWave(t *testing.T, image []byte) {
	s := newSwarm(t, image)
	s.frame('x')
	s.frame(0)
	full, _ := s.count(1, 4)
	least := full
	dir := byte('d')
	for i := 0; i < 6000; i++ {
		key := byte(' ')
		if i%16 == 0 {
			// Follow the middle of the swarm.
			_, ship := s.count(5, 5)
			n, sum := 0, 0
			for p, b := range s.m.Banks[1][:64000] {
				if b>>4 >= 1 && b>>4 <= 4 {
					n++
					sum += p % 320
				}
			}
			if dir = 'd'; n > 0 && sum/n < ship+8 {
				dir = 'a'
			}
			key = dir
		}
		s.frame(key)
		aliens, _ := s.count(1, 4)
		if least < full/4 && aliens > full*3/4 {
			t.Logf("a new wave at frame %d, longest frame %d cycles", i, s.most)
			return
		}
		if aliens > 0 {
			least = min(least, aliens)
		}
		if s.over() {
			t.Logf("lost at frame %d with %d of %d alien pixels left", i, least, full)
			s.frame(0x0d) // play again
			least = full
		}
	}
	t.Errorf("no wave was cleared; %d of %d alien pixels left at best", least, full)
}
