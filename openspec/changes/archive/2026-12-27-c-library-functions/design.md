# Design

ADR 0166 has the decision. The test of the heap keeps 20 blocks of random sizes for 400 turns, fills each with its own number, and checks the numbers before it frees a block. At the end one block of the first size has to fit where the first one was, so nothing may be left over.
