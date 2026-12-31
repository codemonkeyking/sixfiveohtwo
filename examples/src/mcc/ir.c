/* ir.c: the intermediate form between the halves of the compiler (ADR 0206).
 *
 * mcc writes it to a file and mcg65 reads that. It is code for a stack machine in
 * postfix order: a value or a place is at hand, IR_PUSH puts the value on the
 * stack, and an operator takes its left side from there and its right side from
 * the hand. A place is a variable or an address; the value of a place that is an
 * array, a struct or a function is its address. A place is loaded with IR_LOAD.
 *
 * The file is "mcir", the version, the sizes of an int and of a pointer, the
 * alignment, then records up to IR_END. A record is a byte that says what it is, and
 * its operands. They are given here in quotes, a letter for each:
 *
 *   b  a byte: a number, a slot, a function, a global, or yes or no
 *   w  a number of 2 bytes, the low one first, as the others in the file
 *   o  one of the operators below (b)
 *   t  a type: one of those below, and for IR_BLOCK its size (w)
 *   v  a value, which has as many bytes as the type before it
 *   s  text, up to a NUL
 *   d  bytes: how many (b), then these
 *   c  the cases of a switch: how many (b), then value (w) and label (w) of each
 *
 * crates/examples/src/ir.rs prints a file with what stands here, so keep the form of
 * these lines. */

#define IR_VERSION 1

/* Types. Those of the integers are the TY_ handles of types.c. */
#define IR_POINTER 7
#define IR_BLOCK   8 /* a struct, a union or an array */

/* Operators. From IR_LT on the result is an int, 0 or 1. */
#define IR_MUL 0
#define IR_DIV 1
#define IR_MOD 2
#define IR_ADD 3
#define IR_SUB 4
#define IR_SHL 5
#define IR_SHR 6
#define IR_AND 7
#define IR_XOR 8
#define IR_OR  9
#define IR_LT  10
#define IR_LE  11
#define IR_GT  12
#define IR_GE  13
#define IR_EQ  14
#define IR_NE  15

#define IR_END     0  /* "" the end of the file */
#define IR_FILE    1  /* "s" the lines that follow are of this source */
#define IR_LINE    2  /* "w" and this is the line */
#define IR_NOTE    3  /* "s" a comment for a debugger (mcc -g) */

/* Functions and variables. A name comes with the first record of its number. */
#define IR_FUNC    4  /* "bsb" function, name, whether a header of the library declares it */
#define IR_GLOBAL  5  /* "bs" global, name */
#define IR_BEGIN   6  /* "b" the function begins: its parameters follow, then IR_BODY */
#define IR_PARAM   7  /* "btbs" slot, type, whether it is to be a register, note */
#define IR_BODY    8  /* "" */
#define IR_LOCAL   9  /* "btbs" as IR_PARAM */
#define IR_SCOPE   10 /* "b" the variables from this slot on end */
#define IR_FINISH  11 /* "" the end of the function */
#define IR_PRAGMA  12 /* "bw" the functions that follow are 1 paged, 2 resident; line */

/* Values and places. */
#define IR_CONST   13 /* "tv" */
#define IR_STRING  14 /* "w" the address of a string */
#define IR_GPLACE  15 /* "b" the place of a global */
#define IR_FPLACE  16 /* "b" that of a function */
#define IR_VPLACE  17 /* "b" that of the variable in a slot */
#define IR_DPLACE  18 /* "w" that of the data behind a label */
#define IR_OFFSET  19 /* "w" go on by so many bytes, to a member */
#define IR_ADDRESS 20 /* "" the address of the place, as a value */
#define IR_LOAD    21 /* "t" the value in the place */
#define IR_INDEX   22 /* "" the pointer at hand waits for the index of an element */
#define IR_ELEM    23 /* "tww" the place of the element: type of the index, size of an
                       * element, bytes of the array or 0 */
#define IR_TEMP    24 /* "b" copy the struct at hand to the slot, which is the place then */

/* Changes. A place that is set aside waits on a stack of its own. */
#define IR_ASIDE   25 /* "t" set the place aside */
#define IR_STORE   26 /* "t" store the value to it, and keep that at hand */
#define IR_FETCH   27 /* "t" load what is in it, and push that */
#define IR_ASSIGN  28 /* "ottw" operator, type of the place, of the right side, size: apply the
                       * operator, convert and store. Size is for IR_WITHPTR, else 0 */
#define IR_COUNT   29 /* "twb" add this to the place at hand; the value is the new one, or
                       * with 1 the old one */
#define IR_SETVAR  30 /* "b" store the value to the slot, and forget it */
#define IR_DROP    31 /* "" forget the value */

/* Operators. */
#define IR_PUSH    32 /* "t" */
#define IR_CONVERT 33 /* "tt" from, to */
#define IR_BINARY  34 /* "ott" operator, types of the left and the right side */
#define IR_WITHPTR 35 /* "ottw" the same with a pointer: + and - count in steps of this size */
#define IR_KBINARY 36 /* "ottw" as IR_BINARY, but the left side is this constant, not pushed */
#define IR_NEGATE  37 /* "t" */
#define IR_INVERT  38 /* "t" */
#define IR_NOT     39 /* "t" */

/* Choice. The right side of && and || is skipped by way of the label. */
#define IR_ANDALSO 40 /* "tw" what follows is not worked out when this is 0 */
#define IR_ORELSE  41 /* "tw" ... when it is not */
#define IR_JOIN    42 /* "twb" 0 or 1: is the last side true; and this when it was skipped */
#define IR_IF      43 /* "tw" a ? : the second arm begins at the label */
#define IR_ELSE    44 /* "ww" end label, label of the second arm */
#define IR_CHOICE  45 /* "tttw" types of the arms and the result, or void; end label */

/* Statements. */
#define IR_LABEL   46 /* "w" */
#define IR_JUMP    47 /* "w" */
#define IR_JFALSE  48 /* "tw" */
#define IR_JTRUE   49 /* "tw" to a label that has been */
#define IR_CASES   50 /* "wc" jump to the case of the int at hand, else to the label */
#define IR_RETURN  51 /* "t" */

/* Calls. The arguments come between IR_ARGS and the call. */
#define IR_ARGS    52 /* "" */
#define IR_ARG     53 /* "t" */
#define IR_CALL    54 /* "b" the function */
#define IR_CALLPTR 55 /* "" the pointer was pushed before IR_ARGS */

/* Data, which may stand in a function. */
#define IR_GDATA   56 /* "s" the values of the global with this name follow */
#define IR_LDATA   57 /* "w" those of a local, behind this label */
#define IR_VALUE   58 /* "tv" */
#define IR_BYTES   59 /* "d" */
#define IR_ZEROS   60 /* "w" so many bytes */
#define IR_ATGLOB  61 /* "bw" the address of a global, and this added */
#define IR_ATSTR   62 /* "w" that of a string */
#define IR_ATFUNC  63 /* "b" that of a function */
#define IR_DATAEND 64 /* "" */

/* What follows the last function, in this order. */
#define IR_TAIL    65 /* "" */
#define IR_SOURCE  66 /* "s" assembly of the program */
#define IR_LIBRARY 67 /* "s" a part of the library */
#define IR_STRINGS 68 /* "" */
#define IR_STRTEXT 69 /* "w" the bytes of this string follow */
#define IR_ZEROED  70 /* "w" bytes of the globals that begin as zeros */
#define IR_GPOS    71 /* "bw" where such a global is among them */
#define IR_LAST    71

#define IRBLOCK 255
static FILE* irf;
static unsigned char irbuf[IRBLOCK];
static unsigned char irpos;
