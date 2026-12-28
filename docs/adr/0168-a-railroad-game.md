# 168. A railroad game in C, with one search for persons, computers and engines

Date: 2026-12-27

## Status

Accepted. ADR 0181 replaces "Track that touches a city can be shared"

## Context

The owner asked for a train game inspired by the board game 1830 and by the crayon rail games, such as Empire Builder: mostly the second, with a small share market and trains that go out of date from the first. One person should be able to play against computers. The published games' names, maps, cards and texts belong to their owners. And a computer player has to look for ways over a map, which is much work for a 6502 at 1 MHz.

## Decision

- **The game is our own**: "Lakes & Tidewater", with its own map, prices, engines and end, and contracts that are made by chance and priced by distance. Nothing is copied from the published games.
- **The terrain is read from the picture.** The map is polygons of water, hills and mountains, drawn from rough longitudes and latitudes. A milepost has the terrain of the color at its place. So the picture and the rules cannot differ, and there is no table to keep.
- **One search does everything**: what a way costs a person, which way a computer builds, and how an engine runs. It is Dijkstra's, without a queue: the costs are small numbers in an array of bytes, and `memchr` finds the next milepost of a cost. One that is done is 0, so one comparison rejects a neighbor. A search over all of the map takes 1 to 2 seconds.
- **A person points at a place, and the game finds the way there.** Laying track step by step would need a key for each, and the search is there. Who wants another way points at a place between, or chooses the milepost where track starts. From a chosen start the search leaves out own track, which is free otherwise, so that a loop can be closed.
- **Track that touches a city can be shared.** Everywhere else a piece belongs to one railroad. In a first version three rivals shut Boston off in two turns, and the railroad that started there never moved.
- **The money a railroad pays out goes to all ten shares, and what nobody holds is lost.** So keeping the money or paying it out is a choice also when nobody else holds a share.
- **The tests compile the game into a program of their own** (`#define main game`, `#include "rails.c"`) and print what its functions do. The search is compared with another one, in Rust.

## Consequences

- A computer takes some four seconds for its turn, mostly for its search. In a window the CPU can run faster with `-hz`.
- A game takes 15 to 30 turns. Computers look one contract ahead and never at each other, so a person who combines two contracts beats them.
- A game cannot be saved.
- Other C examples can be tested in the same way.
