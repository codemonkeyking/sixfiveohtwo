/* branch.c: branches that grow (ADR 0172).
 *
 * `JEQ label` is a BEQ when that reaches the label, and else a BNE over a JMP. In
 * pass 1 the label is mostly still to come, so the branch counts as short and
 * waits. When it turns out not to reach, it becomes long, and what was defined
 * behind it moves by three: the labels in wlab, and the branches in waits. One
 * that reaches its label also waits, while another between the two may still
 * grow. The host does the same in rounds (crates/assemble/src/branches.rs). */

#define MAXWAIT 64
#define MAXWLAB 128
#define MAXGROW 4096
#define LOWEST  0x0200 /* below it a branch is always long */
#define SHORT   2
#define LONG    5

static unsigned char longs[MAXGROW / 8]; /* a bit for each, for pass 2 */
static unsigned ngrow;                   /* those before this line */

struct wait {
    unsigned at;
    unsigned to;         /* the target, if it is known */
    unsigned sym;        /* else its entry in the symbol table */
    unsigned n;
    unsigned char known;
};
#define FIXED 1
#define MOVES 2          /* the target moves with the code */
static struct wait waits[MAXWAIT];
static struct wait* wend = waits;

static unsigned wlab[MAXWLAB]; /* the entries of the labels since the first one */
static unsigned* wlabend = wlab;

static void setlong(unsigned n)
{
    longs[n >> 3] |= (unsigned char)(1 << (n & 7));
}

/* growone makes a branch long and forgets it. */
static void growone(struct wait* w)
{
    unsigned at = w->at;
    unsigned* l;

    setlong(w->n);
    --wend;
    *w = *wend;
    pc += LONG - SHORT;
    for (w = waits; w != wend; ++w) {
        if (w->at > at) {
            w->at += LONG - SHORT;
        }
        if (w->known == MOVES && w->to > at) {
            w->to += LONG - SHORT;
        }
    }
    for (l = wlab; l != wlabend; ++l) {
        fetchent(*l);
        if (*(unsigned*)(ebuf + 4) > at) {
            *(unsigned*)(ebuf + 4) += LONG - SHORT;
            putent(*l);
        }
    }
}

static unsigned char reaches(unsigned from, unsigned to)
{
    return to - from + 126 < 256; /* from -128 to 127 behind its two bytes */
}

/* settle makes those long that cannot reach. With all, no address before this
 * line may change any more, so those without a target become long too. */
static void settle(unsigned char all)
{
    struct wait* w;
    unsigned char open;

again:
    open = 0;
    for (w = waits; w != wend; ++w) {
        if (w->known ? !reaches(w->at, w->to) : all || pc - w->at > 129) {
            growone(w);
            goto again;
        }
        if (!w->known) {
            open = 1;
        }
    }
    if (!open) {
        wend = waits;
        wlabend = wlab;
    }
}

/* forget drops the branches and labels that nothing can move any more. */
static void forget(void)
{
    struct wait* w;
    struct wait* to;
    unsigned* l;
    unsigned* lto;
    unsigned low = 0xFFFF;

    settle(0);
    for (w = waits; w != wend; ++w) {
        if (!w->known) {
            w->to = w->at;
            if (w->at < low) {
                low = w->at;
            }
        }
    }
    /* One that may grow is between a branch and its target: so may that. */
    w = waits;
    while (w != wend) {
        if ((w->at < low && w->to > low) || (w->to < low && w->at > low)) {
            low = w->at < w->to ? w->at : w->to;
            w = waits;
        } else {
            ++w;
        }
    }
    to = waits;
    for (w = waits; w != wend; ++w) {
        if (w->at >= low) {
            *to = *w;
            ++to;
        }
    }
    wend = to;
    lto = wlab;
    for (l = wlab; l != wlabend; ++l) {
        fetchent(*l);
        if (*(unsigned*)(ebuf + 4) > low) {
            *lto = *l;
            ++lto;
        }
    }
    wlabend = lto;
    if (wend == waits + MAXWAIT || wlabend == wlab + MAXWLAB) {
        die("too many labels between branches", "");
    }
}

/* labelled is called for each label, whose entry is symidx. */
static void labelled(void)
{
    struct wait* w;
    unsigned idx = symidx;

    if (wend == waits) {
        return;
    }
    if (wlabend == wlab + MAXWLAB) {
        forget();
    }
    *wlabend = idx;
    ++wlabend;
    for (w = waits; w != wend; ++w) {
        if (!w->known && w->sym == idx) {
            w->known = MOVES;
            w->to = pc;
        }
    }
    settle(0);
}

/* sizebranch gives a branch of pass 1 its length. known is FIXED when its target
 * is v, and else 0, or MOVES when the target can only be known in pass 2. */
static void sizebranch(unsigned char known, unsigned v, unsigned char named)
{
    unsigned* l;
    unsigned idx = symidx;

    if (ngrow == MAXGROW) {
        die("too many branches that grow", "");
    }
    if (known == MOVES || pc < LOWEST || (known && !reaches(pc, v))) {
        setlong(ngrow);
        pc += LONG;
    } else {
        if (!known || wend != waits) {
            if (wend == waits + MAXWAIT) {
                forget();
            }
            for (l = wlab; known && named && l != wlabend; ++l) {
                if (*l == idx) {
                    known = MOVES;
                    break;
                }
            }
            wend->at = pc;
            wend->to = v;
            wend->sym = idx;
            wend->n = ngrow;
            wend->known = known;
            ++wend;
        }
        pc += SHORT;
    }
    ++ngrow;
    settle(0);
}
