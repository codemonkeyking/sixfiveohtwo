# six.h

What `#include <six.h>` gives a C program, with comments. The header itself, `examples/lib/mcc/six.h`, is short because `mcc` reads it at every build; the names of registers and commands are in `six.def` beside it, which `cpp` reads ([ADR 0123](adr/0123-mcc-kernal-bindings.md)). A test compares both with this page and with `include/kernal.asm`. [c.md](c.md) says how to build and run a program.

A program that only needs `mm_stash`, `mm_fetch`, `six_stat`, `six_queue` and `six_chain` can include `<sixsys.h>` in its place, which adds less code. `<sixpage.h>` declares twelve functions of `six.h`, for a large program that comes near the limit of 254 functions: `k_text`, `k_graph`, `k_cls`, `k_setcol`, `k_getcol`, `k_setpal`, `k_wait`, `k_frame`, `mm_stash`, `mm_fetch`, `mm_fill` and `mm_move`, with the macros `KEYLAT`, `RTCSNAP`, `RTCHOUR`, `RTCMIN` and `RTCSEC`. Include only one of the three.

```c
/* Kernal (include/kernal.asm). Text page 80x24; hires 320x200, 8 bpp. */
void k_text(void);                 /* VIDMOD = 0 (text) */
void k_graph(void);                /* VIDMOD = 1 (bitmap) */
void k_bcls(void);                 /* clear the BANKSEL hires bank */
void k_bcopy(void);                /* copy the BANKSEL hires bank over the other */
void k_cls(void);                  /* blank the text page, home the cursor */
void k_scroll(void);               /* page up one row */
void k_rscroll(void);              /* page down one row */
void k_chrout(char c);                 /* glyph at cursor, advance */
void k_cout(char c);                   /* COUT: $0D new row, $08 back */
void k_plot(unsigned char x, unsigned char y);
void k_setcol(unsigned char packed);   /* (fg << 4) | bg */
unsigned char k_getcol(void);
void k_setpal(unsigned char slot, const unsigned char* rgba);
void k_getpal(unsigned char slot, unsigned char* rgba);
unsigned char k_rnd(void);
unsigned char k_rdkey(void);       /* wait for a key; Return is $0D */
void k_wait(unsigned char jiffies);   /* delay: 17050 cycles each, 1/60 s */
void k_frame(void);                /* BRK: show the page, latch a key */
void k_hplot(unsigned x, unsigned char y, unsigned char color);
void k_hline(unsigned x, unsigned char y, const void* src, unsigned len);
/* Draw glyph c at (x, y) on the BANKSEL bank in HCHINK; with bit 7 of
 * HCHFLAG set, clear pixels take HCHBACK. */
void k_hchar(unsigned x, unsigned char y, char c);
/* Line from (x0, y0) to (x1, y1) in color on the BANKSEL bank; nothing is
 * drawn when an end is outside 0-319 by 0-199. */
void k_line(unsigned x0, unsigned char y0, unsigned x1, unsigned char y1, unsigned char color);
void k_wrap(const char* s, unsigned char x, unsigned char y, unsigned char lastcol);
/* Block entries (ADR 0116). k_print and k_printn print as k_cout does, but in
 * blocks, and '\n' starts a new line. k_printn prints len bytes, NUL included. */
void k_print(const char* s);
void k_printn(const void* buf, unsigned len);
/* Copy (overlap-safe) and fill main memory in one step. */
void k_mcopy(void* dst, const void* src, unsigned len);
void k_mfill(void* dst, unsigned char value, unsigned len);
/* Shapes (ADR 0118) in color on the BANKSEL bank, cut off at the page edge.
 * k_foval, k_frect and k_fpoly fill; k_oval, k_rect and k_poly outline. */
void k_foval(unsigned x, unsigned char y, unsigned char rx, unsigned char ry, unsigned char color);
void k_oval(int x, unsigned char y, unsigned char rx, unsigned char ry, unsigned char color);
#define k_circle(x, y, r, color) k_oval((x), (y), (r), (r), (color))
#define k_disc(x, y, r, color)   k_foval((x), (y), (r), (r), (color))
/* Opposite corners, both included. */
void k_rect(int x0, unsigned char y0, int x1, unsigned char y1, unsigned char color);
void k_frect(int x0, unsigned char y0, int x1, unsigned char y1, unsigned char color);
/* pts is n points, x then y, each from -4096 to 4095. k_fpoly fills by the
 * even-odd rule and returns 0, or 0xFF and draws nothing when n is over 16. */
void k_poly(const int* pts, unsigned char n, unsigned char color);
unsigned char k_fpoly(const int* pts, unsigned char n, unsigned char color);
/* Sprites (ADR 0119): 32 pictures in bank 1, numbered 0-31, 16x16 pixels of 4
 * bits: 128 bytes, the left pixel in the high nibble. Each call returns 0, or
 * 0xFF when refused. k_sprplot takes x and y from 0 to 15. k_sprdraw draws on
 * the BANKSEL bank at any x and y, cut off at the page edge, and leaves out
 * color 0; attr is the palette row times 16, plus SPRFLIPH and SPRFLIPV. */
unsigned char k_sprput(unsigned char n, const void* src);
unsigned char k_sprplot(unsigned char n, unsigned char x, unsigned char y, unsigned char color);
unsigned char k_sprdraw(unsigned char n, int x, int y, unsigned char attr);
#define SPRFLIPH 0x01   /* mirror left to right */
#define SPRFLIPV 0x02   /* mirror top to bottom */

/* Turned sprites (ADR 0120): k_sprturn renders sprite n, turned clockwise by
 * angle/256 of a turn, into picture pic, 0-63, 24x24 pixels of 4 bits. It takes
 * about five frames, so turn once and draw the pictures. k_trndraw draws one
 * where k_sprdraw would draw the unturned sprite, about the same center. */
unsigned char k_sprturn(unsigned char n, unsigned char pic, unsigned char angle);
unsigned char k_trndraw(unsigned char pic, int x, int y, unsigned char attr);
unsigned long k_umul(unsigned a, unsigned b);
long k_smul(int a, int b);
/* 32/16 divide; quotient returned, remainder to *rem unless rem is NULL.
 * A zero divisor returns 0xFFFF and leaves *rem. */
unsigned k_udiv(unsigned long n, unsigned d, unsigned* rem);
int k_sdiv(long n, int d, int* rem);
unsigned k_usqrt(unsigned n);

/* Kernal zero page. */
#define CURCOL   (*(volatile unsigned char*)0x24)
#define CURROW   (*(volatile unsigned char*)0x25)
#define PACKCOL  (*(volatile unsigned char*)0x26)
#define KEYLAT   (*(volatile unsigned char*)0x27)
#define VIDMOD   (*(volatile unsigned char*)0x28)
#define RNDSEED  (*(volatile unsigned*)0x0C)
#define HCHINK   (*(volatile unsigned char*)0x1B)
#define HCHBACK  (*(volatile unsigned char*)0x1C)
#define HCHFLAG  (*(volatile unsigned char*)0x1D)

/* Real-time clock (ADR 0075): store to RTCSNAP, then read the fields. */
#define RTCSNAP  (*(volatile unsigned char*)0x08B0)
#define RTCYEARL (*(volatile unsigned char*)0x08B1)
#define RTCYEARH (*(volatile unsigned char*)0x08B2)
#define RTCMONTH (*(volatile unsigned char*)0x08B3)
#define RTCDAY   (*(volatile unsigned char*)0x08B4)
#define RTCHOUR  (*(volatile unsigned char*)0x08B5)
#define RTCMIN   (*(volatile unsigned char*)0x08B6)
#define RTCSEC   (*(volatile unsigned char*)0x08B7)

/* Interval timer (ADR 0113): set TMRPER in cycles, store TMRRUN to TMRCTL,
 * then store to TMRHALT to sleep until the next tick, and to TMRSTAT after it,
 * or the next sleep returns at once. For an
 * interrupt handler in C see irq.h. */
#define TMRCTL   (*(volatile unsigned char*)0x0890)
#define TMRSTAT  (*(volatile unsigned char*)0x0891)
#define TMRPER   (*(volatile unsigned*)0x0892)
#define TMRCNT   (*(volatile unsigned char*)0x0894)
#define TMRCNTH  (*(volatile unsigned char*)0x0895)
#define TMRHALT  (*(volatile unsigned char*)0x0896)
#define TMRVEC   (*(volatile unsigned*)0x0898)
#define TMRRUN   0x01
#define TMRIRQ   0x02

/* Joystick and mouse (ADR 0157), in a window; without one all read 0. The held
 * arrow keys and the space bar are the joystick. JOYHIT and MOUHIT are what was
 * pressed since the last store to them. JOYONLY in JOYCTL keeps the joystick's
 * keys from KEYLAT. Read MOUX (0-319) first: that captures the place for MOUY
 * (0-199), MOUCOL and MOUROW. MOUON is set while the pointer is on the picture.
 * MOUWHL is the rows the wheel turned since the last store to it, down with more
 * than 0. MOUTYPED in MOUCTL has a click or a turn give k_rdkey the key MOUKEY, once
 * until a store to MOUHIT or MOUWHL (ADR 0188). A gamepad works the joystick too. */
#define JOYSTK   (*(volatile unsigned char*)0x08E0)
#define JOYHIT   (*(volatile unsigned char*)0x08E1)
#define JOYCTL   (*(volatile unsigned char*)0x08E2)
#define MOUBTN   (*(volatile unsigned char*)0x08E4)
#define MOUHIT   (*(volatile unsigned char*)0x08E5)
#define MOUX     (*(volatile unsigned*)0x08E6)
#define MOUY     (*(volatile unsigned char*)0x08E8)
#define MOUCOL   (*(volatile unsigned char*)0x08E9)
#define MOUROW   (*(volatile unsigned char*)0x08EA)
#define MOUWHL   (*(volatile signed char*)0x08EB)
#define MOUCTL   (*(volatile unsigned char*)0x08EC)
#define JOYUP    0x01
#define JOYDOWN  0x02
#define JOYLEFT  0x04
#define JOYRIGHT 0x08
#define JOYFIRE  0x10
#define JOYONLY  0x01
#define MOULEFT  0x01
#define MOURIGHT 0x02
#define MOUMID   0x04
#define MOUON    0x80
#define MOUTYPED 0x01
#define MOUKEY   0x1D

/* Serial line (ADR 0160), when six runs with -serial. SERDATA sends and takes
 * bytes; SERSTAT has SERRX while one is there, SERTX while there is room,
 * SERDCD while nobody is connected and SERDSR without a line. */
#define SERDATA  (*(volatile unsigned char*)0x08F0)
#define SERSTAT  (*(volatile unsigned char*)0x08F1)
#define SERCMD   (*(volatile unsigned char*)0x08F2)
#define SERCTL   (*(volatile unsigned char*)0x08F3)
#define SERRX    0x08
#define SERTX    0x10
#define SERDCD   0x20
#define SERDSR   0x40

/* DCC port to a model railroad (ADR 0201), when six runs with -dcc. While DCCSTAT
 * has DCCEVENT, DCCKIND, DCCNUM and DCCVAL tell what is new, and a store to DCCSTAT
 * takes the next event. For a command store DCCNUM and DCCVAL, then DCCCMD, which
 * reads 0 when the packet has gone out. */
#define DCCSTAT  (*(volatile unsigned char*)0x08D0)
#define DCCKIND  (*(volatile unsigned char*)0x08D1)
#define DCCNUM   (*(volatile unsigned*)0x08D2)
#define DCCVAL   (*(volatile unsigned char*)0x08D4)
#define DCCCMD   (*(volatile unsigned char*)0x08D5)
#define DCCCOUNT (*(volatile unsigned char*)0x08D6)
#define DCCERRS  (*(volatile unsigned char*)0x08D7)
#define DCCEVENT 0x80
#define DCCNONE  0x40
#define DCCAWAY  0x20
#define DCCROOM  0x10
#define DCCTELLS 0x08
#define DCCTURN  1
#define DCCSTOP  2
#define DCCPOWER 3
#define DCCNEW   3
#define DCCCLOSE 1
#define DCCON    2

/* Sound (ADR 0121): three voices, a filter, a volume and a reverb. SNDPER is the period
 * of a wave in cycles; every store acts at once. A waveform with SNDGATE
 * starts a note's envelope, and the waveform alone lets it fade. SNDPER and
 * SNDON are enough for a square wave. */
#define SNDCTL   (*(volatile unsigned char*)0x0900)
#define SNDDUTY  (*(volatile unsigned char*)0x0901)
#define SNDPER   (*(volatile unsigned*)0x0902)
#define SNDAD    (*(volatile unsigned char*)0x0904)
#define SNDSR    (*(volatile unsigned char*)0x0905)
#define SNDCTL2  (*(volatile unsigned char*)0x0910)
#define SNDDUTY2 (*(volatile unsigned char*)0x0911)
#define SNDPER2  (*(volatile unsigned*)0x0912)
#define SNDAD2   (*(volatile unsigned char*)0x0914)
#define SNDSR2   (*(volatile unsigned char*)0x0915)
#define SNDCTL3  (*(volatile unsigned char*)0x0920)
#define SNDDUTY3 (*(volatile unsigned char*)0x0921)
#define SNDPER3  (*(volatile unsigned*)0x0922)
#define SNDAD3   (*(volatile unsigned char*)0x0924)
#define SNDSR3   (*(volatile unsigned char*)0x0925)
#define SNDVOL   (*(volatile unsigned char*)0x0930)
#define SNDFLT   (*(volatile unsigned char*)0x0931)
#define SNDCUT   (*(volatile unsigned*)0x0932)
#define SNDRES   (*(volatile unsigned char*)0x0934)
#define SNDROOM  (*(volatile unsigned char*)0x0935)
#define SNDGATE  0x01
#define SNDSYNC  0x02
#define SNDRING  0x04
#define SNDTEST  0x08
#define SNDTRI   0x10
#define SNDSAW   0x20
#define SNDPUL   0x40
#define SNDNOI   0x80
#define SNDON    (SNDPUL | SNDGATE)
#define SNDLOW   0x10
#define SNDBAND  0x20
#define SNDHIGH  0x40
#define SNDMUTE3 0x80
#define SNDSMP   0x08

/* Samples (ADR 0122, 0126): recorded sound beside the voices. k_wavplay starts
 * a .wav file (PCM of 8 or 16 bits, mono or stereo, 4000 to 44100 Hz) or an
 * MP3 file (MPEG-1 or MPEG-2 Layer III, 16000 to 48000 Hz) and returns 0, or an OS error code (OS_EINVAL for a file it cannot play). The
 * file plays to its end by itself, and SMPCTL & SMPBUSY tells when it is over.
 * It stops when the program ends. SMPVOL 4 is about as loud as a voice. */
unsigned char k_wavplay(const char* path);
void k_wavstop(void);
/* To play sound from memory, set the format in SMPCTL, SMPPER (1/256 cycles a
 * sample), SMPPTR and SMPLEN, then store SMPPUT to SMPCMD, which reads 0xFF
 * when the 8192-byte queue has no room. */
#define SMPCTL   (*(volatile unsigned char*)0x0940)
#define SMPVOL   (*(volatile unsigned char*)0x0941)
#define SMPPER   (*(volatile unsigned*)0x0942)
#define SMPPTR   (*(const void* volatile*)0x0944)
#define SMPLEN   (*(volatile unsigned*)0x0946)
#define SMPCMD   (*(volatile unsigned char*)0x0948)
#define SMPLEFT  (*(volatile unsigned char*)0x0949)
#define SMPLEFTH (*(volatile unsigned char*)0x094A)
#define SMPHND   (*(volatile unsigned char*)0x094B)
#define SMPSIZE  (*(volatile unsigned long*)0x094C)
#define SMPRUN   0x01
#define SMP16    0x02
#define SMPSTER  0x04
#define SMPBUSY  0x80
#define SMPPUT   1
#define SMPCLR   2
#define SMPFILE  3
#define SMPMP3   4

/* Soft switches and BANKSEL (ADR 0064, 0067). A store to a switch flips it. */
#define RAMRDF   (*(volatile unsigned char*)0x0802)
#define RAMRDO   (*(volatile unsigned char*)0x0803)
#define RAMWRF   (*(volatile unsigned char*)0x0804)
#define RAMWRO   (*(volatile unsigned char*)0x0805)
/* 12 KB of RAM under the ROM (ADR 0158): after a store to LCWRO stores to
 * 0xD000-0xFFFF write it, and between LCRDO and LCRDF loads read it. Between
 * those two call no function of the kernal, the OS or stdio, and do not return
 * from main. */
#define LCRDF    (*(volatile unsigned char*)0x0808)
#define LCRDO    (*(volatile unsigned char*)0x0809)
#define LCWRF    (*(volatile unsigned char*)0x080A)
#define LCWRO    (*(volatile unsigned char*)0x080B)
#define LCRDST   (*(volatile unsigned char*)0x0811)
#define LCWRST   (*(volatile unsigned char*)0x0812)
#define PAGE1SW  (*(volatile unsigned char*)0x0854)
#define PAGE2SW  (*(volatile unsigned char*)0x0855)
#define BANKSEL  (*(volatile unsigned char*)0x0870)

/* Memory manager (ADR 0067). Each returns 0 when done, 0xFF when refused. */
#define MMMAIN   (*(volatile unsigned*)0x0880)
#define MMOFF    (*(volatile unsigned*)0x0882)
#define MMBANK   (*(volatile unsigned char*)0x0884)
#define MMLEN    (*(volatile unsigned*)0x0885)
#define MMCMD    (*(volatile unsigned char*)0x0887)
#define MMFILL   (*(volatile unsigned char*)0x0888)
#define MMDST    (*(volatile unsigned*)0x0889)
#define MMDBANK  (*(volatile unsigned char*)0x088B)
/* Rectangles (ADR 0116): store MMRECT or MMRECTK to MMCMD. */
#define MMROWS   (*(volatile unsigned char*)0x0860)
#define MMSSTR   (*(volatile unsigned*)0x0861)
#define MMDSTR   (*(volatile unsigned*)0x0863)
#define MMKEY    (*(volatile unsigned char*)0x0865)
#define MMMAINM  5      /* main MMMAIN to main MMDST */
#define MMMAINF  6      /* fill main at MMMAIN */
#define MMRECT   7      /* copy a rectangle */
#define MMRECTK  8      /* the same, leaving out bytes equal to MMKEY */
/* The packed copy (ADR 0119): MMRECTP expands 4-bit pixels, and MMLEN counts
 * them. MMPAL is the palette row times 16, plus 1 to start at the low nibble
 * and 2 to read right to left. */
#define MMPAL    (*(volatile unsigned char*)0x0866)
#define MMRECTP  9
/* six_stat writes the file's modification time to buf as 4 bytes, least
 * significant first, in seconds. It returns 0, or -1 when there is no such file. */
int six_stat(const char* path, unsigned char* buf);
/* six_queue adds a command line (79 characters at most) for the shell to run
 * when this program returns. It returns 0, or -1 when the queue is full. */
int six_queue(const char* line);
/* six_chain ends this program and starts the image at path in its place, with
 * line as the words of its command, at most 254 characters; a \001 is a space
 * inside a word. The shell sees one program, and the status of the second. It
 * returns only when it cannot load the image, always -1, with all files closed. */
int six_chain(const char* path, const char* line);
unsigned char mm_stash(const void* main, unsigned char bank, unsigned off, unsigned len);
unsigned char mm_fetch(void* main, unsigned char bank, unsigned off, unsigned len);
unsigned char mm_fill(unsigned char bank, unsigned off, unsigned len, unsigned char value);
unsigned char mm_move(unsigned char bank, unsigned src, unsigned dst, unsigned len);
unsigned char mm_copy(unsigned char bank, unsigned src, unsigned char dbank, unsigned dst, unsigned len);
/* Copy rows of width bytes from off in bank to dst in dbank (1-3), adding
 * stride and dstride after each row: 320 on a hires page. bank 0 is main
 * memory, with off the address. mm_rectkey leaves out bytes equal to key, so
 * the background shows there. Nothing is clipped. */
unsigned char mm_rect(unsigned char bank, unsigned off, unsigned stride, unsigned char dbank, unsigned dst, unsigned dstride, unsigned width, unsigned char rows);
unsigned char mm_rectkey(unsigned char bank, unsigned off, unsigned stride, unsigned char dbank, unsigned dst, unsigned dstride, unsigned width, unsigned char rows, unsigned char key);

/* Text bank offsets in aux bank 1. */
#define TXGLYPH  0x0400u
#define TXCOLOR  0x0B80u
#define TXPAL    0x1300u
#define TXSPRITE 0x2000u
#define TXTURNED 0x3000u

/* The error codes that k_wavplay and OS calls return: OS_ENOENT 2, OS_EIO 5,
 * OS_ENOEXEC 8, OS_EBADF 9, OS_EACCES 13, OS_EBUSY 16, OS_EEXIST 17,
 * OS_ENOTDIR 20, OS_EISDIR 21, OS_EINVAL 22, OS_EMFILE 24, OS_EFBIG 27,
 * OS_ENOSYS 38, OS_EBUILD 200. OS_EXITST is the exit status. */
```
