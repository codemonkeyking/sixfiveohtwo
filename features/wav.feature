Feature: Playing .wav and MP3 files (ADR 0122, 0126)

  Background:
    Given a reset processor
    And a file workspace
    And the root has the C tools
    And the root has the sample program "play"

  Scenario: play plays a file to its end
    Given the file "tone.wav" is a 1000 Hz tone of 1000 ms
    And a mounted root
    And the samples are recorded
    When I enter the shell command "play tone.wav"
    And the program runs to its end
    Then 1000 Hz is heard for 1000 ms
    And the shell shows "play tone.wav\n/$ "

  Scenario: A key stops play and does not reach the shell
    Given the file "tone.wav" is a 1000 Hz tone of 5000 ms
    And a mounted root
    And the samples are recorded
    When I enter the shell command "play tone.wav" and type "q"
    Then the samples stop within 50 ms
    And the shell shows "play tone.wav\n/$ "

  Scenario: play plays an MP3 file to its end
    Given the root has the file "tone.mp3" from "crates/sound/testdata/mono22050.mp3"
    And a mounted root
    And the samples are recorded
    When I enter the shell command "play tone.mp3"
    And the program runs to its end
    Then 1000 Hz is heard for 1000 ms
    And the shell shows "play tone.mp3\n/$ "

  Scenario: A key stops an MP3 file
    Given the root has the file "tone.mp3" from "crates/sound/testdata/mono22050.mp3"
    And a mounted root
    And the samples are recorded
    When I enter the shell command "play tone.mp3" and type "q"
    Then the samples stop within 50 ms
    And the shell shows "play tone.mp3\n/$ "

  Scenario: A name may hold a space
    Given the file "my tone.wav" is a 500 Hz tone of 200 ms
    And a mounted root
    And the samples are recorded
    When I enter the shell command "play my tone.wav"
    And the program runs to its end
    Then 500 Hz is heard for 200 ms

  Scenario Outline: play says what is wrong
    Given I write the file "notes.txt":
      """
      Not a sound, but long enough to hold a header.
      """
    And a mounted root
    When I enter the shell command "<command>"
    Then the shell shows "<message>\n/$ "

    Examples:
      | command        | message                                                                      |
      | play           | usage: play file                                                             |
      | play none.wav  | play: none.wav: No such file or directory                                    |
      | play notes.txt | play: notes.txt: Not a WAV or MP3 file that can be played                    |
      | play /bin      | play: /bin: Is a directory                                                   |

  Scenario: A C program plays a file beside its music
    Given the file "tone.wav" is a 2000 Hz tone of 600 ms
    And I write the file "both.c":
      """
      #include <six.h>
      int main(void) {
        if (k_wavplay("tone.wav")) {
          return 1;
        }
        SNDPER = 2046;
        SNDCTL = SNDTRI | SNDGATE;
        k_wait(48);
        SNDCTL = 0;
        return 0;
      }
      """
    And a mounted root
    And the samples are recorded
    When I enter the shell command "./both.c"
    Then 2000 Hz is heard for 600 ms
    And 500 Hz is heard for 800 ms

  Scenario: A C program plays an MP3 file
    Given the root has the file "tone.mp3" from "crates/sound/testdata/stereo44100.mp3"
    And I write the file "one.c":
      """
      #include <six.h>
      int main(void) {
        if (k_wavplay("tone.mp3")) {
          return 1;
        }
        while (SMPCTL & SMPBUSY) {
          k_wait(48);
        }
        return 0;
      }
      """
    And a mounted root
    And the samples are recorded
    When I enter the shell command "./one.c"
    Then 1000 Hz is heard for 1000 ms
