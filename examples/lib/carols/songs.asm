; songs.asm - twenty Christmas songs for organ, the data of carols.c and xmas.c
; (ADR 0115, ADR 0131). The programs read a song from the file when it is about
; to play, so that they do not hold all of them.
;
; Assemble it after a change, in the shell: asm lib/carols/songs.asm. The result
; is the file songs beside this one. It is data, not a program: with an origin
; of 0 a label is the place of its bytes in the file, less the two bytes that
; hold the origin.
;
; First comes a record of 11 bytes for each song: where its title, its melody,
; its harmony, its bass and its end are, two bytes each, and how many ticks a
; sixteenth takes. A song is its title, with a zero after it, and the three
; parts. A part is pairs of a note and its length, and ends with two zeros.
;
; The melodies are traditional or from the 19th century, and the harmony and
; bass were written for this demo.

; Notes count semitones as in tune.h (ADR 0178), where C1 is 1; an S is a sharp.
; RR is a rest. The program plays the bass an octave lower than it is here.
RR  = 0
C3  = 25
CS3 = 26
D3  = 27
DS3 = 28
E3  = 29
F3  = 30
FS3 = 31
G3  = 32
GS3 = 33
A3  = 34
AS3 = 35
B3  = 36
C4  = 37
CS4 = 38
D4  = 39
DS4 = 40
E4  = 41
F4  = 42
FS4 = 43
G4  = 44
GS4 = 45
A4  = 46
AS4 = 47
B4  = 48
C5  = 49
CS5 = 50
D5  = 51
DS5 = 52
E5  = 53
F5  = 54
FS5 = 55
G5  = 56

; Lengths in sixteenths.
S   = 1
E   = 2
ED  = 3
Q   = 4
QD  = 6
H   = 8
HD  = 12
W   = 16

* = $0000
  .byte <jingle, >jingle, <jingle1, >jingle1, <jingle2, >jingle2, <jingle3, >jingle3, <tree, >tree, 5
  .byte <tree, >tree, <tree1, >tree1, <tree2, >tree2, <tree3, >tree3, <deck, >deck, 8
  .byte <deck, >deck, <deck1, >deck1, <deck2, >deck2, <deck3, >deck3, <wish, >wish, 5
  .byte <wish, >wish, <wish1, >wish1, <wish2, >wish2, <wish3, >wish3, <night, >night, 5
  .byte <night, >night, <night1, >night1, <night2, >night2, <night3, >night3, <faith, >faith, 7
  .byte <faith, >faith, <faith1, >faith1, <faith2, >faith2, <faith3, >faith3, <joy, >joy, 7
  .byte <joy, >joy, <joy1, >joy1, <joy2, >joy2, <joy3, >joy3, <hark, >hark, 9
  .byte <hark, >hark, <hark1, >hark1, <hark2, >hark2, <hark3, >hark3, <noel, >noel, 6
  .byte <noel, >noel, <noel1, >noel1, <noel2, >noel2, <noel3, >noel3, <rest, >rest, 8
  .byte <rest, >rest, <rest1, >rest1, <rest2, >rest2, <rest3, >rest3, <king, >king, 6
  .byte <king, >king, <king1, >king1, <king2, >king2, <king3, >king3, <angel, >angel, 6
  .byte <angel, >angel, <angel1, >angel1, <angel2, >angel2, <angel3, >angel3, <manger, >manger, 6
  .byte <manger, >manger, <manger1, >manger1, <manger2, >manger2, <manger3, >manger3, <child, >child, 8
  .byte <child, >child, <child1, >child1, <child2, >child2, <child3, >child3, <kings, >kings, 7
  .byte <kings, >kings, <kings1, >kings1, <kings2, >kings2, <kings3, >kings3, <holly, >holly, 7
  .byte <holly, >holly, <holly1, >holly1, <holly2, >holly2, <holly3, >holly3, <ding, >ding, 7
  .byte <ding, >ding, <ding1, >ding1, <ding2, >ding2, <ding3, >ding3, <dulci, >dulci, 6
  .byte <dulci, >dulci, <dulci1, >dulci1, <dulci2, >dulci2, <dulci3, >dulci3, <jolly, >jolly, 6
  .byte <jolly, >jolly, <jolly1, >jolly1, <jolly2, >jolly2, <jolly3, >jolly3, <eman, >eman, 6
  .byte <eman, >eman, <eman1, >eman1, <eman2, >eman2, <eman3, >eman3, <end, >end, 7

; Jingle Bells, the chorus: James Lord Pierpont, 1857. G major.
jingle:
  .text "Jingle Bells"
  .byte 0
jingle1:
  .byte B4,Q, B4,Q, B4,H, B4,Q, B4,Q, B4,H, B4,Q, D5,Q, G4,QD, A4,E, B4,W
  .byte C5,Q, C5,Q, C5,QD, C5,E, C5,Q, B4,Q, B4,Q, B4,E, B4,E
  .byte B4,Q, A4,Q, A4,Q, B4,Q, A4,H, D5,H
  .byte B4,Q, B4,Q, B4,H, B4,Q, B4,Q, B4,H, B4,Q, D5,Q, G4,QD, A4,E, B4,W
  .byte C5,Q, C5,Q, C5,QD, C5,E, C5,Q, B4,Q, B4,Q, B4,E, B4,E
  .byte D5,Q, D5,Q, C5,Q, A4,Q, G4,W
  .byte 0, 0
jingle2:
  .byte G4,Q, G4,Q, G4,H, G4,Q, G4,Q, G4,H, G4,Q, B4,Q, D4,QD, FS4,E, G4,W
  .byte E4,Q, E4,Q, E4,QD, E4,E, E4,Q, D4,Q, D4,Q, D4,E, D4,E
  .byte G4,Q, E4,Q, E4,Q, G4,Q, FS4,H, FS4,H
  .byte G4,Q, G4,Q, G4,H, G4,Q, G4,Q, G4,H, G4,Q, B4,Q, D4,QD, FS4,E, G4,W
  .byte E4,Q, E4,Q, E4,QD, E4,E, E4,Q, D4,Q, D4,Q, D4,E, D4,E
  .byte FS4,Q, FS4,Q, D4,Q, C4,Q, B3,W
  .byte 0, 0
jingle3:
  .byte G3,W, G3,W, G3,W, G3,W, C3,W, C3,Q, G3,HD, G3,Q, A3,H, G3,Q, D3,W, G3,W
  .byte G3,W, G3,W, G3,W, C3,W, C3,Q, G3,HD, D3,W, G3,W
  .byte 0, 0

; O Tannenbaum (O Christmas Tree): German traditional tune, in print by
; 1799. F major.
tree:
  .text "O Tannenbaum"
  .byte 0
tree1:
  .byte C4,E, F4,ED, F4,S, F4,QD, G4,E, A4,ED, A4,S, A4,QD, A4,E
  .byte G4,E, A4,E, AS4,Q, E4,Q, G4,Q, F4,Q, RR,E
  .byte C4,E, F4,ED, F4,S, F4,QD, G4,E, A4,ED, A4,S, A4,QD, A4,E
  .byte G4,E, A4,E, AS4,Q, E4,Q, G4,Q, F4,Q, RR,E
  .byte C5,E, C5,ED, A4,S, D5,QD, C5,E, C5,ED, AS4,S, AS4,QD, AS4,E
  .byte AS4,ED, G4,S, C5,QD, AS4,E, AS4,ED, A4,S, A4,Q, RR,E
  .byte C4,E, F4,ED, F4,S, F4,QD, G4,E, A4,ED, A4,S, A4,QD, A4,E
  .byte G4,E, A4,E, AS4,Q, E4,Q, G4,Q, F4,Q, RR,E
  .byte 0, 0
tree2:
  .byte A3,E, A3,ED, A3,S, A3,QD, E4,E, F4,ED, F4,S, F4,QD, F4,E
  .byte E4,E, F4,E, G4,Q, C4,Q, AS3,Q, A3,Q, RR,E
  .byte A3,E, A3,ED, A3,S, A3,QD, E4,E, F4,ED, F4,S, F4,QD, F4,E
  .byte E4,E, F4,E, G4,Q, C4,Q, AS3,Q, A3,Q, RR,E
  .byte F4,E, F4,ED, F4,S, F4,QD, F4,E, E4,ED, G4,S, G4,QD, G4,E
  .byte E4,ED, E4,S, E4,QD, G4,E, G4,ED, F4,S, F4,Q, RR,E
  .byte A3,E, A3,ED, A3,S, A3,QD, E4,E, F4,ED, F4,S, F4,QD, F4,E
  .byte E4,E, F4,E, G4,Q, C4,Q, AS3,Q, A3,Q, RR,E
  .byte 0, 0
tree3:
  .byte F3,E, F3,HD, F3,HD, C3,HD, C3,Q, F3,H, F3,HD, F3,HD, C3,HD, C3,Q, F3,H
  .byte F3,Q, AS3,H, C4,HD, C4,HD, C4,Q, F3,H, F3,HD, F3,HD, C3,HD, C3,Q, F3,Q
  .byte RR,E
  .byte 0, 0

; Deck the Halls (Nos Galan): Welsh traditional tune, 18th century.
; F major.
deck:
  .text "Deck the Halls"
  .byte 0
deck1:
  .byte C5,QD, AS4,E, A4,Q, G4,Q, F4,Q, G4,Q, A4,Q, F4,Q
  .byte G4,E, A4,E, AS4,E, G4,E, A4,QD, G4,E, F4,Q, E4,Q, F4,H
  .byte C5,QD, AS4,E, A4,Q, G4,Q, F4,Q, G4,Q, A4,Q, F4,Q
  .byte G4,E, A4,E, AS4,E, G4,E, A4,QD, G4,E, F4,Q, E4,Q, F4,H
  .byte G4,QD, A4,E, AS4,Q, G4,Q, A4,QD, AS4,E, C5,Q, G4,Q
  .byte A4,E, B4,E, C5,Q, D5,E, E5,E, F5,Q, E5,Q, D5,Q, C5,H
  .byte C5,QD, AS4,E, A4,Q, G4,Q, F4,Q, G4,Q, A4,Q, F4,Q
  .byte D5,E, D5,E, D5,E, D5,E, C5,QD, AS4,E, A4,Q, G4,Q, F4,H
  .byte 0, 0
deck2:
  .byte A4,QD, G4,E, F4,Q, E4,Q, A3,Q, C4,Q, C4,Q, A3,Q
  .byte E4,E, F4,E, G4,E, E4,E, F4,QD, E4,E, C4,Q, C4,Q, A3,H
  .byte A4,QD, G4,E, F4,Q, E4,Q, A3,Q, C4,Q, C4,Q, A3,Q
  .byte E4,E, F4,E, G4,E, E4,E, F4,QD, E4,E, C4,Q, C4,Q, A3,H
  .byte E4,QD, F4,E, G4,Q, E4,Q, F4,QD, G4,E, A4,Q, E4,Q
  .byte F4,E, G4,E, E4,Q, F4,E, G4,E, A4,Q, G4,Q, F4,Q, E4,H
  .byte A4,QD, G4,E, F4,Q, E4,Q, A3,Q, C4,Q, C4,Q, A3,Q
  .byte AS4,E, AS4,E, AS4,E, AS4,E, A4,QD, G4,E, C4,Q, AS3,Q, A3,H
  .byte 0, 0
deck3:
  .byte F3,HD, C3,Q, F3,Q, C3,Q, F3,H, C3,H, F3,H, F3,Q, C3,Q, F3,H, F3,HD
  .byte C3,Q, F3,Q, C3,Q, F3,H, C3,H, F3,H, F3,Q, C3,Q, F3,H, C3,W, F3,HD, C3,Q
  .byte F3,Q, C3,Q, D3,H, C3,Q, AS3,Q, C4,H, F3,HD, C3,Q, F3,Q, C3,Q, F3,H
  .byte AS3,H, F3,H, F3,Q, C3,Q, F3,H
  .byte 0, 0

; We Wish You a Merry Christmas: English West Country traditional.
; G major.
wish:
  .text "We Wish You a Merry Christmas"
  .byte 0
wish1:
  .byte D4,Q, G4,Q, G4,E, A4,E, G4,E, FS4,E, E4,Q, E4,Q, E4,Q
  .byte A4,Q, A4,E, B4,E, A4,E, G4,E, FS4,Q, D4,Q, D4,Q
  .byte B4,Q, B4,E, C5,E, B4,E, A4,E, G4,Q, E4,Q, D4,E, D4,E
  .byte E4,Q, A4,Q, FS4,Q, G4,H
  .byte D4,Q, G4,Q, G4,Q, G4,Q, FS4,H, FS4,Q, G4,Q, FS4,Q, E4,Q, D4,H, A4,Q
  .byte B4,Q, A4,Q, G4,Q, D5,Q, D4,Q, D4,E, D4,E, E4,Q, A4,Q, FS4,Q, G4,H
  .byte D4,Q, G4,Q, G4,E, A4,E, G4,E, FS4,E, E4,Q, E4,Q, E4,Q
  .byte A4,Q, A4,E, B4,E, A4,E, G4,E, FS4,Q, D4,Q, D4,Q
  .byte B4,Q, B4,E, C5,E, B4,E, A4,E, G4,Q, E4,Q, D4,E, D4,E
  .byte E4,Q, A4,Q, FS4,Q, G4,H
  .byte 0, 0
wish2:
  .byte B3,Q, B3,Q, B3,E, C4,E, B3,E, A3,E, G3,Q, G3,Q, G3,Q
  .byte CS4,Q, CS4,E, D4,E, CS4,E, B3,E, A3,Q, FS3,Q, FS3,Q
  .byte DS4,Q, DS4,E, E4,E, DS4,E, C4,E, B3,Q, G3,Q, B3,E, B3,E
  .byte C4,Q, C4,Q, A3,Q, B3,H
  .byte B3,Q, B3,Q, B3,Q, B3,Q, A3,H, A3,Q, B3,Q, A3,Q, G3,Q, FS3,H, FS4,Q
  .byte G4,Q, FS4,Q, E4,Q, FS4,Q, FS3,Q, FS3,E, FS3,E, C4,Q, C4,Q, A3,Q, B3,H
  .byte B3,Q, B3,Q, B3,E, C4,E, B3,E, A3,E, G3,Q, G3,Q, G3,Q
  .byte CS4,Q, CS4,E, D4,E, CS4,E, B3,E, A3,Q, FS3,Q, FS3,Q
  .byte DS4,Q, DS4,E, E4,E, DS4,E, C4,E, B3,Q, G3,Q, B3,E, B3,E
  .byte C4,Q, C4,Q, A3,Q, B3,H
  .byte 0, 0
wish3:
  .byte G3,Q, G3,HD, C3,HD, A3,HD, D3,HD, G3,HD, G3,HD, C3,Q, D3,H, G3,HD
  .byte G3,HD, D3,HD, G3,Q, D3,Q, C3,Q, D3,HD, G3,Q, D3,Q, C3,Q, D3,HD, C3,Q
  .byte D3,H, G3,HD, G3,HD, C3,HD, A3,HD, D3,HD, G3,HD, G3,HD, C3,Q, D3,H, G3,H
  .byte 0, 0

; Silent Night (Stille Nacht): Franz Xaver Gruber, 1818. C major.
night:
  .text "Silent Night"
  .byte 0
night1:
  .byte G4,QD, A4,E, G4,Q, E4,HD
  .byte G4,QD, A4,E, G4,Q, E4,HD
  .byte D5,H, D5,Q, B4,HD, C5,H, C5,Q, G4,HD
  .byte A4,H, A4,Q, C5,QD, B4,E, A4,Q
  .byte G4,QD, A4,E, G4,Q, E4,HD
  .byte A4,H, A4,Q, C5,QD, B4,E, A4,Q
  .byte G4,QD, A4,E, G4,Q, E4,HD
  .byte D5,H, D5,Q, F5,QD, D5,E, B4,Q, C5,HD, E5,HD
  .byte C5,Q, G4,Q, E4,Q, G4,QD, F4,E, D4,Q, C4,HD
  .byte 0, 0
night2:
  .byte E4,QD, F4,E, E4,Q, C4,HD
  .byte E4,QD, F4,E, E4,Q, C4,HD
  .byte F4,H, F4,Q, G4,HD, E4,H, E4,Q, E4,HD
  .byte F4,H, F4,Q, A4,QD, G4,E, F4,Q
  .byte E4,QD, F4,E, E4,Q, C4,HD
  .byte F4,H, F4,Q, A4,QD, G4,E, F4,Q
  .byte E4,QD, F4,E, E4,Q, C4,HD
  .byte F4,H, F4,Q, B4,QD, G4,E, G4,Q, E4,HD, G4,HD
  .byte E4,Q, E4,Q, C4,Q, B3,QD, B3,E, B3,Q, E3,HD
  .byte 0, 0
night3:
  .byte C3,HD, C3,HD, C3,HD, C3,HD, G3,HD, G3,HD, C3,HD, C3,HD, F3,HD, F3,HD
  .byte C3,HD, C3,HD, F3,HD, F3,HD, C3,HD, C3,HD, G3,HD, G3,HD, C3,HD, C3,HD
  .byte C3,HD, G3,HD, C3,HD
  .byte 0, 0

; O Come, All Ye Faithful (Adeste Fideles): John Francis Wade, 1751.
; G major.
faith:
  .text "O Come, All Ye Faithful"
  .byte 0
faith1:
  .byte G4,Q, G4,H, D4,Q, G4,Q, A4,H, D4,H, B4,Q, A4,Q, B4,Q, C5,Q
  .byte B4,H, A4,Q, G4,Q, G4,H, FS4,Q, E4,Q, FS4,Q, G4,Q, A4,Q, B4,Q
  .byte FS4,H, E4,QD, D4,E, D4,HD, RR,Q
  .byte D5,H, C5,Q, B4,Q, C5,H, B4,H, A4,Q, B4,Q, G4,Q, A4,Q
  .byte FS4,QD, E4,E, D4,Q, G4,Q
  .byte G4,Q, FS4,Q, G4,Q, A4,Q, G4,H, D4,Q, B4,Q
  .byte B4,Q, A4,Q, B4,Q, C5,Q, B4,H, A4,Q, B4,Q
  .byte C5,Q, B4,Q, A4,Q, G4,Q, FS4,H, G4,Q, C5,Q, B4,H, A4,QD, G4,E, G4,HD
  .byte 0, 0
faith2:
  .byte B3,Q, B3,H, B3,Q, B3,Q, FS4,H, A3,H, G4,Q, FS4,Q, G4,Q, A4,Q
  .byte G4,H, FS4,Q, D4,Q, E4,H, D4,Q, CS4,Q, D4,Q, E4,Q, FS4,Q, G4,Q
  .byte D4,H, CS4,QD, A3,E, FS3,HD, RR,Q
  .byte B4,H, A4,Q, G4,Q, A4,H, G4,H, FS4,Q, G4,Q, E4,Q, CS4,Q
  .byte D4,QD, CS4,E, A3,Q, B3,Q
  .byte B3,Q, A3,Q, B3,Q, C4,Q, B3,H, B3,Q, G4,Q
  .byte G4,Q, FS4,Q, G4,Q, A4,Q, G4,H, FS4,Q, G4,Q
  .byte A4,Q, G4,Q, FS4,Q, E4,Q, D4,H, E4,Q, E4,Q, D4,H, C4,QD, B3,E, B3,HD
  .byte 0, 0
faith3:
  .byte G3,Q, G3,W, D3,W, G3,Q, D3,Q, G3,Q, D3,Q, G3,H, D3,Q, G3,Q, C3,H, D3,Q
  .byte A3,Q, D3,Q, C3,Q, D3,Q, G3,Q, D3,H, A3,H, D3,HD, RR,Q, G3,H, D3,Q, G3,Q
  .byte D3,H, G3,H, D3,Q, G3,Q, C3,Q, A3,Q, D3,HD, G3,Q, G3,Q, D3,Q, G3,Q, D3,Q
  .byte G3,W, G3,Q, D3,Q, G3,Q, D3,Q, G3,H, D3,Q, G3,Q, D3,Q, G3,Q, D3,Q, C3,Q
  .byte D3,H, C3,H, G3,H, D3,H, G3,HD
  .byte 0, 0

; Joy to the World: Lowell Mason, 1839, after Handel. D major.
joy:
  .text "Joy to the World"
  .byte 0
joy1:
  .byte D5,Q, CS5,ED, B4,S, A4,QD, G4,E, FS4,Q, E4,Q, D4,QD, A4,E
  .byte B4,QD, B4,E, CS5,QD, CS5,E, D5,QD, D5,E
  .byte D5,E, CS5,E, B4,E, A4,E, A4,ED, G4,S, FS4,E, D5,E
  .byte D5,E, CS5,E, B4,E, A4,E, A4,ED, G4,S, FS4,E, FS4,E
  .byte FS4,E, FS4,E, FS4,E, FS4,S, G4,S, A4,QD, G4,S, FS4,S
  .byte E4,E, E4,E, E4,E, E4,S, FS4,S, G4,QD, FS4,S, E4,S
  .byte D4,E, D5,Q, B4,E, A4,ED, G4,S, FS4,E, G4,E, FS4,Q, E4,Q, D4,H
  .byte 0, 0
joy2:
  .byte FS4,Q, A4,ED, G4,S, FS4,QD, E4,E, D4,Q, CS4,Q, A3,QD, FS4,E
  .byte G4,QD, G4,E, A4,QD, A4,E, FS4,QD, FS4,E
  .byte FS4,E, E4,E, D4,E, FS4,E, FS4,ED, E4,S, D4,E, FS4,E
  .byte FS4,E, E4,E, D4,E, FS4,E, FS4,ED, E4,S, D4,E, D4,E
  .byte D4,E, D4,E, D4,E, D4,S, E4,S, FS4,QD, E4,S, D4,S
  .byte CS4,E, CS4,E, CS4,E, CS4,S, D4,S, E4,QD, D4,S, CS4,S
  .byte A3,E, FS4,Q, G4,E, FS4,ED, E4,S, D4,E, E4,E, D4,Q, CS4,Q, FS3,H
  .byte 0, 0
joy3:
  .byte D3,Q, A3,Q, D3,H, D3,Q, A3,Q, D3,H, G3,H, A3,H, D3,H, D3,H, D3,H, D3,H
  .byte D3,H, D3,H, D3,H, A3,H, A3,H, D3,H, D3,H, D3,Q, A3,Q, D3,H
  .byte 0, 0

; Hark! The Herald Angels Sing: Felix Mendelssohn, 1840. G major.
hark:
  .text "Hark! The Herald Angels Sing"
  .byte 0
hark1:
  .byte D4,Q, G4,Q, G4,QD, FS4,E, G4,Q, B4,Q, B4,Q, A4,Q
  .byte D5,Q, D5,Q, D5,QD, C5,E, B4,Q, A4,Q, B4,H
  .byte D4,Q, G4,Q, G4,QD, FS4,E, G4,Q, B4,Q, B4,Q, A4,Q
  .byte D5,Q, A4,Q, A4,QD, FS4,E, FS4,Q, E4,Q, D4,H
  .byte D5,Q, D5,Q, D5,Q, G4,Q, C5,Q, B4,Q, B4,Q, A4,Q
  .byte D5,Q, D5,Q, D5,Q, G4,Q, C5,Q, B4,Q, B4,Q, A4,Q
  .byte E5,Q, E5,Q, E5,Q, D5,Q, C5,Q, B4,Q, C5,H
  .byte A4,Q, B4,E, C5,E, D5,QD, G4,E, G4,Q, A4,Q, B4,H
  .byte E5,QD, E5,E, E5,Q, D5,Q, C5,Q, B4,Q, C5,H
  .byte A4,Q, B4,E, C5,E, D5,QD, G4,E, G4,Q, A4,Q, G4,H
  .byte 0, 0
hark2:
  .byte B3,Q, B3,Q, B3,QD, A3,E, B3,Q, G4,Q, G4,Q, FS4,Q
  .byte B4,Q, B4,Q, B4,QD, A4,E, G4,Q, FS4,Q, G4,H
  .byte B3,Q, B3,Q, B3,QD, A3,E, B3,Q, G4,Q, G4,Q, FS4,Q
  .byte FS4,Q, FS4,Q, CS4,QD, D4,E, D4,Q, CS4,Q, A3,H
  .byte B4,Q, B4,Q, B4,Q, D4,Q, A4,Q, G4,Q, G4,Q, FS4,Q
  .byte B4,Q, B4,Q, B4,Q, D4,Q, A4,Q, G4,Q, G4,Q, FS4,Q
  .byte G4,Q, G4,Q, G4,Q, B4,Q, A4,Q, G4,Q, A4,H
  .byte FS4,Q, G4,E, A4,E, B4,QD, B3,E, B3,Q, FS4,Q, G4,H
  .byte G4,QD, G4,E, G4,Q, B4,Q, A4,Q, G4,Q, A4,H
  .byte FS4,Q, G4,E, A4,E, B4,QD, B3,E, B3,Q, C4,Q, B3,H
  .byte 0, 0
hark3:
  .byte G3,W, G3,HD, D3,Q, G3,W, G3,Q, D3,Q, G3,H, G3,W, G3,HD, D3,Q, D3,H
  .byte A3,H, D3,Q, A3,Q, D3,H, G3,W, D3,Q, G3,H, D3,Q, G3,W, D3,Q, G3,H, D3,Q
  .byte C3,HD, G3,Q, D3,Q, G3,Q, D3,H, D3,Q, G3,HD, G3,Q, D3,Q, G3,H, C3,HD
  .byte G3,Q, D3,Q, G3,Q, D3,H, D3,Q, G3,HD, G3,Q, D3,Q, G3,H
  .byte 0, 0

; The First Noel: English (Cornish) traditional, in print by 1833.
; D major.
noel:
  .text "The First Noel"
  .byte 0
noel1:
  .byte FS4,E, E4,E, D4,QD, E4,E, FS4,E, G4,E, A4,H, B4,E, CS5,E
  .byte D5,Q, CS5,Q, B4,Q, A4,H, B4,E, CS5,E, D5,Q, CS5,Q, B4,Q
  .byte A4,Q, B4,Q, CS5,Q, D5,Q, A4,Q, G4,Q, FS4,H
  .byte FS4,E, E4,E, D4,QD, E4,E, FS4,E, G4,E, A4,H, B4,E, CS5,E
  .byte D5,Q, CS5,Q, B4,Q, A4,H, B4,E, CS5,E, D5,Q, CS5,Q, B4,Q
  .byte A4,Q, B4,Q, CS5,Q, D5,Q, A4,Q, G4,Q, FS4,H
  .byte FS4,E, E4,E, D4,QD, E4,E, FS4,E, G4,E, A4,H, D5,E, CS5,E
  .byte B4,H, B4,Q, A4,HD, D5,Q, CS5,Q, B4,Q, A4,Q, B4,Q, CS5,Q
  .byte D5,Q, A4,Q, G4,Q, FS4,HD
  .byte 0, 0
noel2:
  .byte D4,E, CS4,E, A3,QD, CS4,E, D4,E, E4,E, FS4,H, G4,E, A4,E
  .byte FS4,Q, A4,Q, G4,Q, FS4,H, G4,E, A4,E, FS4,Q, A4,Q, G4,Q
  .byte FS4,Q, G4,Q, A4,Q, FS4,Q, FS4,Q, E4,Q, D4,H
  .byte D4,E, CS4,E, A3,QD, CS4,E, D4,E, E4,E, FS4,H, G4,E, A4,E
  .byte FS4,Q, A4,Q, G4,Q, FS4,H, G4,E, A4,E, FS4,Q, A4,Q, G4,Q
  .byte FS4,Q, G4,Q, A4,Q, FS4,Q, FS4,Q, E4,Q, D4,H
  .byte D4,E, CS4,E, A3,QD, CS4,E, D4,E, E4,E, FS4,H, FS4,E, A4,E
  .byte G4,H, G4,Q, FS4,HD, FS4,Q, A4,Q, G4,Q, FS4,Q, G4,Q, A4,Q
  .byte FS4,Q, FS4,Q, E4,Q, D4,HD
  .byte 0, 0
noel3:
  .byte D3,Q, D3,HD, D3,H, A3,Q, D3,Q, A3,Q, G3,Q, D3,H, A3,Q, D3,Q, A3,Q, G3,Q
  .byte D3,Q, G3,Q, A3,Q, D3,H, A3,Q, D3,HD, D3,HD, D3,H, A3,Q, D3,Q, A3,Q
  .byte G3,Q, D3,H, A3,Q, D3,Q, A3,Q, G3,Q, D3,Q, G3,Q, A3,Q, D3,H, A3,Q, D3,HD
  .byte D3,HD, D3,HD, G3,HD, D3,HD, D3,Q, A3,Q, G3,Q, D3,Q, G3,Q, A3,Q, D3,H
  .byte A3,Q, D3,HD
  .byte 0, 0

; God Rest Ye Merry, Gentlemen: English traditional, 18th century or
; earlier. E minor.
rest:
  .text "God Rest Ye Merry, Gentlemen"
  .byte 0
rest1:
  .byte E4,Q, E4,Q, B4,Q, B4,Q, A4,Q, G4,Q, FS4,Q, E4,Q, D4,Q
  .byte E4,Q, FS4,Q, G4,Q, A4,Q, B4,HD
  .byte E4,Q, E4,Q, B4,Q, B4,Q, A4,Q, G4,Q, FS4,Q, E4,Q, D4,Q
  .byte E4,Q, FS4,Q, G4,Q, A4,Q, B4,HD
  .byte B4,Q, C5,Q, A4,Q, B4,Q, C5,Q, D5,Q, E5,Q, B4,Q, A4,Q
  .byte G4,Q, E4,Q, FS4,Q, G4,Q, A4,H, G4,Q, A4,Q
  .byte B4,H, C5,Q, B4,Q, B4,Q, A4,Q, G4,Q, FS4,Q, E4,H, G4,E, FS4,E, E4,Q
  .byte A4,H, G4,Q, A4,Q, B4,Q, C5,Q, D5,Q, E5,Q, B4,Q, A4,Q, G4,Q, FS4,Q
  .byte E4,HD
  .byte 0, 0
rest2:
  .byte G3,Q, G3,Q, G4,Q, G4,Q, FS4,Q, E4,Q, D4,Q, C4,Q, B3,Q
  .byte G3,Q, A3,Q, B3,Q, C4,Q, DS4,HD
  .byte G3,Q, G3,Q, G4,Q, G4,Q, FS4,Q, E4,Q, D4,Q, C4,Q, B3,Q
  .byte G3,Q, A3,Q, B3,Q, C4,Q, DS4,HD
  .byte G4,Q, E4,Q, C4,Q, D4,Q, E4,Q, FS4,Q, G4,Q, G4,Q, FS4,Q
  .byte E4,Q, C4,Q, D4,Q, E4,Q, FS4,H, E4,Q, FS4,Q
  .byte G4,H, A4,Q, G4,Q, G4,Q, FS4,Q, E4,Q, DS4,Q, B3,H, E4,E, D4,E, C4,Q
  .byte FS4,H, E4,Q, FS4,Q, G4,Q, A4,Q, B4,Q, C5,Q, G4,Q, FS4,Q, E4,Q, DS4,Q
  .byte G3,HD
  .byte 0, 0
rest3:
  .byte E3,Q, E3,HD, B3,Q, E3,Q, D3,Q, A3,Q, G3,Q, E3,Q, B3,Q, E3,Q, A3,Q
  .byte B3,HD, E3,Q, E3,HD, B3,Q, E3,Q, D3,Q, A3,Q, G3,Q, E3,Q, B3,Q, E3,Q
  .byte A3,Q, B3,HD, E3,Q, A3,H, G3,Q, A3,Q, B3,Q, E3,H, B3,Q, C4,H, B3,Q, E3,Q
  .byte B3,H, E3,Q, B3,Q, E3,H, A3,Q, E3,Q, E3,Q, B3,Q, E3,Q, B3,Q, E3,HD, A3,Q
  .byte B3,H, E3,Q, B3,Q, E3,Q, A3,Q, G3,Q, A3,Q, E3,Q, B3,Q, E3,Q, B3,Q, E3,HD
  .byte 0, 0

; Good King Wenceslas (Tempus adest floridum): Piae Cantiones, 1582.
; G major.
king:
  .text "Good King Wenceslas"
  .byte 0
king1:
  .byte G4,Q, G4,Q, G4,Q, A4,Q, G4,Q, G4,Q, D4,H
  .byte E4,Q, D4,Q, E4,Q, FS4,Q, G4,H, G4,H
  .byte G4,Q, G4,Q, G4,Q, A4,Q, G4,Q, G4,Q, D4,H
  .byte E4,Q, D4,Q, E4,Q, FS4,Q, G4,H, G4,H
  .byte D5,Q, C5,Q, B4,Q, A4,Q, B4,Q, A4,Q, G4,H
  .byte E4,Q, D4,Q, E4,Q, FS4,Q, G4,H, G4,H
  .byte D4,Q, D4,Q, E4,Q, FS4,Q, G4,Q, G4,Q, A4,H
  .byte D5,Q, C5,Q, B4,Q, A4,Q, G4,H, C5,H, G4,W
  .byte 0, 0
king2:
  .byte B3,Q, B3,Q, B3,Q, C4,Q, B3,Q, B3,Q, FS3,H
  .byte G3,Q, FS3,Q, G3,Q, A3,Q, B3,H, B3,H
  .byte B3,Q, B3,Q, B3,Q, C4,Q, B3,Q, B3,Q, FS3,H
  .byte G3,Q, FS3,Q, G3,Q, A3,Q, B3,H, B3,H
  .byte B4,Q, A4,Q, G4,Q, FS4,Q, G4,Q, FS4,Q, B3,H
  .byte G3,Q, FS3,Q, G3,Q, A3,Q, B3,H, B3,H
  .byte FS3,Q, FS3,Q, G3,Q, A3,Q, B3,Q, B3,Q, C4,H
  .byte B4,Q, A4,Q, G4,Q, FS4,Q, E4,H, E4,H, B3,W
  .byte 0, 0
king3:
  .byte G3,HD, D3,Q, G3,H, D3,H, C3,Q, D3,Q, C3,Q, D3,Q, G3,W, G3,HD, D3,Q
  .byte G3,H, D3,H, C3,Q, D3,Q, C3,Q, D3,Q, G3,W, G3,Q, D3,Q, G3,Q, D3,Q, G3,Q
  .byte D3,Q, G3,H, C3,Q, D3,Q, C3,Q, D3,Q, G3,W, D3,H, C3,Q, D3,Q, G3,H, D3,H
  .byte G3,Q, D3,Q, G3,Q, D3,Q, C3,W, G3,W
  .byte 0, 0

; Angels We Have Heard on High (Gloria): French traditional, 18th century.
; F major.
angel:
  .text "Angels We Have Heard on High"
  .byte 0
angel1:
  .byte A4,Q, A4,Q, A4,Q, C5,Q, C5,QD, AS4,E, A4,H
  .byte A4,Q, G4,Q, A4,Q, C5,Q, A4,QD, G4,E, F4,H
  .byte A4,Q, A4,Q, A4,Q, C5,Q, C5,QD, AS4,E, A4,H
  .byte A4,Q, G4,Q, A4,Q, C5,Q, A4,QD, G4,E, F4,H
  .byte C5,H, D5,E, C5,E, AS4,E, A4,E, AS4,H, C5,E, AS4,E, A4,E, G4,E
  .byte A4,H, AS4,E, A4,E, G4,E, F4,E, G4,QD, C4,E, C4,H
  .byte F4,Q, G4,Q, A4,Q, AS4,Q, A4,H, G4,H
  .byte C5,H, D5,E, C5,E, AS4,E, A4,E, AS4,H, C5,E, AS4,E, A4,E, G4,E
  .byte A4,H, AS4,E, A4,E, G4,E, F4,E, G4,QD, C4,E, C4,H
  .byte F4,Q, G4,Q, A4,Q, AS4,Q, A4,H, G4,H
  .byte F4,W
  .byte 0, 0
angel2:
  .byte F4,Q, F4,Q, F4,Q, A4,Q, A4,QD, G4,E, F4,H
  .byte F4,Q, E4,Q, F4,Q, A4,Q, F4,QD, E4,E, A3,H
  .byte F4,Q, F4,Q, F4,Q, A4,Q, A4,QD, G4,E, F4,H
  .byte F4,Q, E4,Q, F4,Q, A4,Q, F4,QD, E4,E, A3,H
  .byte A4,H, AS4,E, A4,E, G4,E, F4,E, G4,H, A4,E, G4,E, F4,E, E4,E
  .byte F4,H, G4,E, F4,E, E4,E, D4,E, E4,QD, E3,E, E3,H
  .byte A3,Q, AS3,Q, C4,Q, D4,Q, C4,H, AS3,H
  .byte A4,H, AS4,E, A4,E, G4,E, F4,E, G4,H, A4,E, G4,E, F4,E, E4,E
  .byte F4,H, G4,E, F4,E, E4,E, D4,E, E4,QD, E3,E, E3,H
  .byte A3,Q, AS3,Q, C4,Q, D4,Q, C4,H, AS3,H
  .byte A3,W
  .byte 0, 0
angel3:
  .byte F3,W, F3,W, F3,Q, C3,Q, F3,H, F3,W, F3,W, F3,W, F3,Q, C3,Q, F3,H, F3,W
  .byte F3,H, C3,H, C3,W, F3,H, C3,H, C3,W, F3,Q, C3,Q, F3,Q, AS3,Q, F3,H, C3,H
  .byte F3,H, C3,H, C3,W, F3,H, C3,H, C3,W, F3,Q, C3,Q, F3,Q, AS3,Q, F3,H, C3,H
  .byte F3,W
  .byte 0, 0

; Away in a Manger: James R. Murray, 1887. F major.
manger:
  .text "Away in a Manger"
  .byte 0
manger1:
  .byte C5,Q, C5,QD, AS4,E, A4,Q, A4,Q, G4,Q, F4,Q, F4,Q, E4,Q, D4,Q, C4,H, C4,Q
  .byte C4,QD, D4,E, C4,Q, C4,Q, G4,Q, E4,Q, D4,Q, C4,Q, F4,Q, A4,H, C5,Q, C5,QD
  .byte AS4,E, A4,Q, A4,Q, G4,Q, F4,Q, F4,Q, E4,Q, D4,Q, C4,H, C4,Q, AS4,QD
  .byte A4,E, G4,Q, A4,Q, G4,Q, F4,Q, G4,Q, D4,Q, E4,Q, F4,H
  .byte 0, 0
manger2:
  .byte A4,Q, A4,QD, F4,E, F4,Q, F4,Q, C4,Q, C4,Q, AS3,Q, AS3,Q, AS3,Q, A3,H
  .byte A3,Q, G3,QD, G3,E, G3,Q, G3,Q, C4,Q, C4,Q, A3,Q, A3,Q, C4,Q, F4,H, F4,Q
  .byte F4,QD, F4,E, F4,Q, F4,Q, C4,Q, C4,Q, AS3,Q, AS3,Q, AS3,Q, A3,H, A3,Q
  .byte E4,QD, E4,E, E4,Q, F4,Q, C4,Q, C4,Q, C4,Q, G3,Q, C4,Q, C4,H
  .byte 0, 0
manger3:
  .byte F3,W, F3,HD, AS3,HD, F3,HD, C3,HD, C3,HD, F3,HD, F3,HD, F3,HD, F3,HD
  .byte AS3,HD, F3,HD, C3,HD, F3,HD, C3,HD, F3,H
  .byte 0, 0

; What Child Is This:
; Greensleeves: English traditional tune, 1580. E minor.
child:
  .text "What Child Is This?"
  .byte 0
child1:
  .byte E4,Q, G4,H, A4,Q, B4,QD, C5,E, B4,Q, A4,H, FS4,Q, D4,QD, E4,E, FS4,Q
  .byte G4,H, E4,Q, E4,QD, DS4,E, E4,Q, FS4,H, DS4,Q, B3,H, E4,Q, G4,H, A4,Q
  .byte B4,QD, C5,E, B4,Q, A4,H, FS4,Q, D4,QD, E4,E, FS4,Q, G4,QD, FS4,E, E4,Q
  .byte DS4,QD, CS4,E, DS4,Q, E4,HD, E4,HD, D5,HD, D5,QD, CS5,E, B4,Q, A4,H
  .byte FS4,Q, D4,QD, E4,E, FS4,Q, G4,H, E4,Q, E4,QD, DS4,E, E4,Q, FS4,H, DS4,Q
  .byte B3,HD, D5,HD, D5,QD, CS5,E, B4,Q, A4,H, FS4,Q, D4,QD, E4,E, FS4,Q, G4,QD
  .byte FS4,E, E4,Q, DS4,QD, CS4,E, DS4,Q, E4,H
  .byte 0, 0
child2:
  .byte B3,Q, E4,H, E4,Q, G4,QD, G4,E, G4,Q, FS4,H, D4,Q, A3,QD, A3,E, D4,Q
  .byte E4,H, B3,Q, C4,QD, C4,E, C4,Q, B3,H, B3,Q, FS3,H, B3,Q, E4,H, E4,Q
  .byte G4,QD, G4,E, G4,Q, FS4,H, D4,Q, A3,QD, A3,E, D4,Q, E4,QD, B3,E, B3,Q
  .byte B3,QD, FS3,E, B3,Q, B3,HD, B3,HD, G4,HD, G4,QD, G4,E, G4,Q, FS4,H, D4,Q
  .byte A3,QD, A3,E, D4,Q, E4,H, B3,Q, C4,QD, C4,E, C4,Q, B3,H, B3,Q, FS3,HD
  .byte G4,HD, G4,QD, G4,E, G4,Q, FS4,H, D4,Q, A3,QD, A3,E, D4,Q, E4,QD, B3,E
  .byte B3,Q, B3,QD, FS3,E, B3,Q, B3,H
  .byte 0, 0
child3:
  .byte E3,W, E3,HD, D3,HD, D3,HD, E3,HD, C3,HD, B3,HD, B3,H, E3,W, E3,HD, D3,HD
  .byte D3,HD, E3,HD, B3,HD, E3,HD, E3,HD, G3,HD, G3,HD, D3,HD, D3,HD, E3,HD
  .byte C3,HD, B3,HD, B3,HD, G3,HD, G3,HD, D3,HD, D3,HD, E3,HD, B3,HD, E3,H
  .byte 0, 0

; We Three Kings: John Henry Hopkins Jr., 1857. E minor and G major.
kings:
  .text "We Three Kings"
  .byte 0
kings1:
  .byte B4,Q, A4,E, G4,Q, E4,E, FS4,E, G4,E, FS4,E, E4,QD, B4,Q, A4,E, G4,Q
  .byte E4,E, FS4,E, G4,E, FS4,E, E4,QD, G4,Q, G4,E, A4,Q, A4,E, B4,Q, B4,E
  .byte D5,E, C5,E, B4,E, A4,E, B4,E, A4,E, G4,Q, FS4,E, E4,HD, FS4,HD, G4,Q
  .byte G4,E, G4,Q, D4,E, G4,Q, E4,E, G4,QD, G4,Q, G4,E, G4,Q, D4,E, G4,Q, E4,E
  .byte G4,QD, G4,Q, G4,E, A4,Q, B4,E, C5,Q, B4,E, A4,Q, B4,E, G4,Q, G4,E, G4,Q
  .byte D4,E, G4,Q, E4,E, G4,QD
  .byte 0, 0
kings2:
  .byte G4,Q, E4,E, E4,Q, B3,E, DS4,E, DS4,E, DS4,E, B3,QD, E4,Q, E4,E, E4,Q
  .byte B3,E, DS4,E, DS4,E, DS4,E, B3,QD, D4,Q, D4,E, FS4,Q, FS4,E, G4,Q, G4,E
  .byte G4,E, G4,E, G4,E, E4,E, E4,E, E4,E, DS4,Q, DS4,E, B3,HD, D4,HD, D4,Q
  .byte D4,E, D4,Q, B3,E, C4,Q, C4,E, D4,QD, D4,Q, D4,E, D4,Q, B3,E, C4,Q, C4,E
  .byte D4,QD, D4,Q, D4,E, FS4,Q, FS4,E, G4,Q, G4,E, FS4,Q, FS4,E, D4,Q, D4,E
  .byte D4,Q, B3,E, C4,Q, C4,E, D4,QD
  .byte 0, 0
kings3:
  .byte E3,HD, B3,QD, E3,QD, E3,HD, B3,QD, E3,QD, G3,QD, D3,QD, G3,HD, A3,QD
  .byte B3,QD, E3,HD, D3,HD, G3,HD, C3,QD, G3,QD, G3,HD, C3,QD, G3,HD, D3,QD
  .byte C3,QD, D3,QD, G3,HD, C3,QD, G3,QD
  .byte 0, 0

; The Holly and the Ivy:
; English traditional, as Cecil Sharp collected it. G major.
holly:
  .text "The Holly and the Ivy"
  .byte 0
holly1:
  .byte G4,E, G4,E, G4,E, G4,Q, E5,Q, D5,Q, B4,QD, G4,E, G4,E, G4,E, G4,Q, E5,Q
  .byte D5,H, D5,E, C5,E, B4,E, A4,E, G4,Q, B4,E, B4,E, E4,Q, D4,Q, G4,E, A4,E
  .byte B4,E, C5,E, B4,Q, A4,Q, G4,10, G4,E, G4,E, G4,E, G4,Q, E5,Q, D5,Q, B4,QD
  .byte G4,E, G4,E, G4,E, G4,Q, E5,Q, D5,H, D5,E, C5,E, B4,E, A4,E, G4,Q, B4,E
  .byte B4,E, E4,Q, D4,Q, G4,E, A4,E, B4,E, C5,E, B4,Q, A4,Q, G4,10
  .byte 0, 0
holly2:
  .byte D4,E, D4,E, D4,E, D4,Q, C5,Q, B4,Q, G4,QD, D4,E, D4,E, D4,E, D4,Q, C5,Q
  .byte B4,H, B4,E, G4,E, G4,E, D4,E, D4,Q, G4,E, G4,E, C4,Q, B3,Q, D4,E, D4,E
  .byte G4,E, G4,E, G4,Q, FS4,Q, D4,10, D4,E, D4,E, D4,E, D4,Q, C5,Q, B4,Q
  .byte G4,QD, D4,E, D4,E, D4,E, D4,Q, C5,Q, B4,H, B4,E, G4,E, G4,E, D4,E, D4,Q
  .byte G4,E, G4,E, C4,Q, B3,Q, D4,E, D4,E, G4,E, G4,E, G4,Q, FS4,Q, D4,10
  .byte 0, 0
holly3:
  .byte G3,10, C3,Q, G3,HD, G3,H, C3,Q, G3,HD, G3,HD, C3,Q, G3,H, G3,H, D3,Q
  .byte G3,HD, G3,H, C3,Q, G3,HD, G3,H, C3,Q, G3,HD, G3,HD, C3,Q, G3,H, G3,H
  .byte D3,Q, G3,10
  .byte 0, 0

; Ding Dong Merrily on High:
; the Branle de l'Official, in print by 1589. G major.
ding:
  .text "Ding Dong Merrily on High"
  .byte 0
ding1:
  .byte G4,Q, G4,Q, A4,E, G4,E, FS4,E, E4,E, D4,HD, D4,Q, E4,Q, G4,Q, G4,Q
  .byte FS4,Q, G4,H, G4,H, G4,Q, G4,Q, A4,E, G4,E, FS4,E, E4,E, D4,HD, D4,Q
  .byte E4,Q, G4,Q, G4,Q, FS4,Q, G4,H, G4,H, D5,QD, C5,E, B4,E, C5,E, D5,E, B4,E
  .byte C5,QD, B4,E, A4,E, B4,E, C5,E, A4,E, B4,QD, A4,E, G4,E, A4,E, B4,E, G4,E
  .byte A4,QD, G4,E, FS4,E, G4,E, A4,E, FS4,E, G4,QD, FS4,E, E4,E, FS4,E, G4,E
  .byte E4,E, FS4,QD, E4,E, D4,Q, D4,Q, E4,Q, G4,Q, G4,Q, FS4,Q, G4,H, G4,H
  .byte D5,QD, C5,E, B4,E, C5,E, D5,E, B4,E, C5,QD, B4,E, A4,E, B4,E, C5,E, A4,E
  .byte B4,QD, A4,E, G4,E, A4,E, B4,E, G4,E, A4,QD, G4,E, FS4,E, G4,E, A4,E
  .byte FS4,E, G4,QD, FS4,E, E4,E, FS4,E, G4,E, E4,E, FS4,QD, E4,E, D4,Q, D4,Q
  .byte E4,Q, G4,Q, G4,Q, FS4,Q, G4,H, G4,H
  .byte 0, 0
ding2:
  .byte D4,Q, D4,Q, D4,E, D4,E, D4,E, B3,E, A3,HD, A3,Q, C4,Q, C4,Q, D4,Q, D4,Q
  .byte D4,H, D4,H, D4,Q, D4,Q, D4,E, D4,E, D4,E, B3,E, A3,HD, A3,Q, C4,Q, C4,Q
  .byte D4,Q, D4,Q, D4,H, D4,H, G4,QD, G4,E, G4,E, G4,E, G4,E, G4,E, A4,QD, E4,E
  .byte E4,E, E4,E, E4,E, E4,E, G4,QD, D4,E, D4,E, D4,E, D4,E, D4,E, D4,QD, D4,E
  .byte D4,E, D4,E, D4,E, D4,E, E4,QD, B3,E, B3,E, B3,E, B3,E, B3,E, D4,QD, A3,E
  .byte A3,Q, A3,Q, C4,Q, C4,Q, D4,Q, D4,Q, D4,H, D4,H, G4,QD, G4,E, G4,E, G4,E
  .byte G4,E, G4,E, A4,QD, E4,E, E4,E, E4,E, E4,E, E4,E, G4,QD, D4,E, D4,E, D4,E
  .byte D4,E, D4,E, D4,QD, D4,E, D4,E, D4,E, D4,E, D4,E, E4,QD, B3,E, B3,E, B3,E
  .byte B3,E, B3,E, D4,QD, A3,E, A3,Q, A3,Q, C4,Q, C4,Q, D4,Q, D4,Q, D4,H, D4,H
  .byte 0, 0
ding3:
  .byte G3,W, D3,W, C3,H, D3,H, G3,W, G3,W, D3,W, C3,H, D3,H, G3,W, G3,W, A3,W
  .byte G3,W, D3,W, E3,W, D3,W, C3,H, D3,H, G3,W, G3,W, A3,W, G3,W, D3,W, E3,W
  .byte D3,W, C3,H, D3,H, G3,W
  .byte 0, 0

; Good Christian Men, Rejoice:
; In dulci jubilo: German, 14th century. F major.
dulci:
  .text "Good Christian Men, Rejoice"
  .byte 0
dulci1:
  .byte F4,E, F4,Q, F4,E, A4,Q, AS4,E, C5,Q, D5,E, C5,Q, C5,E, F4,Q, F4,E, A4,Q
  .byte AS4,E, C5,Q, D5,E, C5,QD, C5,Q, D5,E, C5,Q, AS4,E, A4,QD, F4,Q, F4,E
  .byte G4,Q, G4,E, A4,Q, G4,E, F4,Q, G4,E, A4,Q, A4,E, C5,Q, D5,E, C5,Q, AS4,E
  .byte A4,QD, F4,Q, F4,E, G4,Q, G4,E, A4,Q, G4,E, F4,Q, G4,E, A4,QD, D4,Q, D4,E
  .byte E4,Q, E4,E, F4,QD, C5,QD, A4,Q, A4,E, G4,Q, G4,E, F4,10
  .byte 0, 0
dulci2:
  .byte C4,E, C4,Q, C4,E, F4,Q, F4,E, A4,Q, A4,E, A4,Q, A4,E, C4,Q, C4,E, F4,Q
  .byte F4,E, A4,Q, A4,E, A4,QD, A4,Q, A4,E, A4,Q, F4,E, F4,QD, C4,Q, C4,E, E4,Q
  .byte E4,E, E4,Q, E4,E, C4,Q, C4,E, F4,Q, F4,E, A4,Q, A4,E, A4,Q, F4,E, F4,QD
  .byte C4,Q, C4,E, E4,Q, E4,E, E4,Q, E4,E, C4,Q, C4,E, C4,QD, AS3,Q, AS3,E
  .byte C4,Q, C4,E, C4,QD, F4,QD, F4,Q, F4,E, E4,Q, E4,E, C4,10
  .byte 0, 0
dulci3:
  .byte F3,14, F3,HD, F3,HD, F3,HD, F3,HD, F3,HD, C3,HD, F3,HD, F3,HD, F3,HD
  .byte C3,HD, F3,HD, AS3,QD, C3,QD, F3,HD, F3,QD, C3,QD, F3,10
  .byte 0, 0

; Jolly Old Saint Nicholas: American, 19th century. G major.
jolly:
  .text "Jolly Old Saint Nicholas"
  .byte 0
jolly1:
  .byte B4,E, B4,E, B4,E, B4,E, A4,E, A4,E, A4,Q, G4,E, G4,E, G4,E, G4,E, B4,H
  .byte E4,E, E4,E, E4,E, E4,E, D4,E, D4,E, G4,Q, A4,E, G4,E, A4,E, B4,E, A4,H
  .byte B4,E, B4,E, B4,E, B4,E, A4,E, A4,E, A4,Q, G4,E, G4,E, G4,E, G4,E, B4,H
  .byte E4,E, E4,E, E4,E, E4,E, D4,E, D4,E, G4,Q, A4,E, G4,E, A4,E, B4,E, G4,H
  .byte B4,E, B4,E, B4,E, B4,E, A4,E, A4,E, A4,Q, G4,E, G4,E, G4,E, G4,E, B4,H
  .byte E4,E, E4,E, E4,E, E4,E, D4,E, D4,E, G4,Q, A4,E, G4,E, A4,E, B4,E, A4,H
  .byte B4,E, B4,E, B4,E, B4,E, A4,E, A4,E, A4,Q, G4,E, G4,E, G4,E, G4,E, B4,H
  .byte E4,E, E4,E, E4,E, E4,E, D4,E, D4,E, G4,Q, A4,E, G4,E, A4,E, B4,E, G4,H
  .byte 0, 0
jolly2:
  .byte G4,E, G4,E, G4,E, G4,E, FS4,E, FS4,E, FS4,Q, E4,E, E4,E, E4,E, E4,E
  .byte G4,H, C4,E, C4,E, C4,E, C4,E, B3,E, B3,E, D4,Q, D4,E, D4,E, FS4,E, FS4,E
  .byte FS4,H, G4,E, G4,E, G4,E, G4,E, FS4,E, FS4,E, FS4,Q, E4,E, E4,E, E4,E
  .byte E4,E, G4,H, C4,E, C4,E, C4,E, C4,E, B3,E, B3,E, D4,Q, D4,E, D4,E, FS4,E
  .byte FS4,E, D4,H, G4,E, G4,E, G4,E, G4,E, FS4,E, FS4,E, FS4,Q, E4,E, E4,E
  .byte E4,E, E4,E, G4,H, C4,E, C4,E, C4,E, C4,E, B3,E, B3,E, D4,Q, D4,E, D4,E
  .byte FS4,E, FS4,E, FS4,H, G4,E, G4,E, G4,E, G4,E, FS4,E, FS4,E, FS4,Q, E4,E
  .byte E4,E, E4,E, E4,E, G4,H, C4,E, C4,E, C4,E, C4,E, B3,E, B3,E, D4,Q, D4,E
  .byte D4,E, FS4,E, FS4,E, D4,H
  .byte 0, 0
jolly3:
  .byte G3,H, D3,H, E3,H, G3,H, C3,H, G3,H, D3,W, G3,H, D3,H, E3,H, G3,H, C3,H
  .byte G3,H, D3,H, G3,H, G3,H, D3,H, E3,H, G3,H, C3,H, G3,H, D3,W, G3,H, D3,H
  .byte E3,H, G3,H, C3,H, G3,H, D3,H, G3,H
  .byte 0, 0

; O Come, O Come, Emmanuel: Veni Emmanuel: French, 15th century. E minor.
eman:
  .text "O Come, O Come, Emmanuel"
  .byte 0
eman1:
  .byte E4,Q, G4,Q, B4,Q, B4,Q, B4,Q, A4,E, C5,E, B4,E, A4,E, G4,H, A4,Q, B4,Q
  .byte G4,Q, E4,Q, G4,Q, A4,E, FS4,E, E4,E, D4,E, E4,HD, A4,Q, A4,Q, E4,Q, E4,Q
  .byte FS4,Q, G4,E, FS4,E, E4,Q, D4,HD, G4,Q, A4,Q, B4,Q, B4,Q, B4,Q, A4,E
  .byte C5,E, B4,E, A4,E, G4,H, D5,Q, D5,HD, B4,Q, B4,HD, B4,Q, A4,E, C5,E, B4,E
  .byte A4,E, G4,H, A4,Q, B4,Q, G4,Q, E4,Q, G4,Q, A4,E, FS4,E, E4,E, D4,E, E4,HD
  .byte 0, 0
eman2:
  .byte B3,Q, E4,Q, G4,Q, G4,Q, G4,Q, E4,E, A4,E, G4,E, D4,E, D4,H, E4,Q, G4,Q
  .byte D4,Q, B3,Q, E4,Q, D4,E, D4,E, A3,E, A3,E, B3,HD, E4,Q, E4,Q, C4,Q, C4,Q
  .byte D4,Q, D4,E, D4,E, A3,Q, A3,HD, D4,Q, D4,Q, G4,Q, G4,Q, G4,Q, E4,E, A4,E
  .byte G4,E, D4,E, D4,H, G4,Q, G4,HD, G4,Q, G4,HD, G4,Q, E4,E, A4,E, G4,E, D4,E
  .byte D4,H, E4,Q, G4,Q, D4,Q, B3,Q, E4,Q, D4,E, D4,E, A3,E, A3,E, B3,HD
  .byte 0, 0
eman3:
  .byte E3,20, A3,Q, G3,HD, A3,Q, G3,H, E3,H, D3,H, E3,HD, A3,W, D3,24, G3,20
  .byte A3,Q, G3,HD, G3,W, E3,20, A3,Q, G3,HD, A3,Q, G3,H, E3,H, D3,H, E3,HD
  .byte 0, 0
end:
