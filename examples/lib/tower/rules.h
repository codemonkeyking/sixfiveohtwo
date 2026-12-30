/* rules.h: the rules of a file, for tower.c (ADR 0202). A rule is a line:
 *
 *     when turnout 12 thrown then turnout 13 closed
 *     when turnout 3 closed then show "Branch line" after 2.5
 *
 * docs/c.md has all conditions and actions. */

#define RULES    64
#define TEXTS    2000           /* of all rules together */
#define TIMES    8              /* so often in ten seconds, */
#define CIRCLE   600            /* or 600 jiffies, is too often */
#define WORD     15
#define TURNOUTS 2040           /* DCC has no more */
#define LINE     120

struct rule {
    unsigned char kind;         /* the condition: POWER or TURNOUT */
    unsigned number;
    unsigned char value;
    unsigned char act;          /* the action: TURNOUT, STOP or SHOW */
    unsigned to;
    unsigned char set;
    unsigned after;             /* tenths of a second, or 0 */
    char* text;
    unsigned line;
    unsigned char off;          /* it went in a circle */
    unsigned char fired;        /* how often, up to TIMES, */
    unsigned char next;         /* and the place for its next time */
};

static struct rule rules[RULES];
static long times[RULES][TIMES];
static unsigned char rule_count;
static unsigned rule_line;      /* the one that is read */
static unsigned char rules_on = 1;
static char texts[TEXTS];
static unsigned texts_used;

static void forget_rules(void)
{
    rule_count = 0;
    texts_used = 0;
    rules_on = 1;
}

/* ---- reading ---- */

static char* at;                /* what of the line is left */
static char word[WORD + 1];     /* its next word, in small letters */

static unsigned char blank(char c)
{
    return c == ' ' || c == '\t' || c == '\r' || c == '\n';
}

static void next_word(void)
{
    unsigned char n = 0;
    char c;

    while (blank(*at)) {
        ++at;
    }
    while (*at && !blank(*at)) {
        c = *at;
        ++at;
        if (c >= 'A' && c <= 'Z') {
            c += 32;
        }
        if (n < WORD) {
            word[n] = c;
            ++n;
        }
    }
    word[n] = 0;
}

static unsigned char is(char* s)
{
    return strcmp(word, s) == 0;
}

/* The number that s is, or 65535. */
static unsigned value_of(char* s)
{
    unsigned n = 0;
    unsigned char digits = 0;

    for (; *s; ++s) {
        if (*s < '0' || *s > '9' || ++digits > 5 || n > 6552) {
            return 65535u;
        }
        n = n * 10 + (*s - '0');
    }
    return digits ? n : 65535u;
}

/* What a condition or an action is about. */
static unsigned char kind;
static unsigned number;
static unsigned char value;

/* One of two words, of which the first is 1. */
static char* either(char* yes, char* no, char* wrong)
{
    next_word();
    if (is(yes)) {
        value = 1;
    } else if (is(no)) {
        value = 0;
    } else {
        return wrong;
    }
    return NULL;
}

static char* read_turnout(void)
{
    kind = TURNOUT;
    next_word();
    number = value_of(word);
    if (number == 0 || number > TURNOUTS) {
        return "a turnout has a number from 1 to 2040";
    }
    return either("closed", "thrown", "a turnout is thrown or closed");
}

static char* read_condition(void)
{
    number = 0;
    if (is("turnout")) {
        return read_turnout();
    }
    if (is("power")) {
        kind = POWER;
        return either("on", "off", "the power is on or off");
    }
    return "a condition is of a turnout or the power";
}

/* The text between quotes goes to the others. */
static char* read_text(struct rule* r)
{
    r->text = texts + texts_used;
    while (blank(*at)) {
        ++at;
    }
    if (*at != '"') {
        return "a text is between \" and \"";
    }
    for (++at; *at != '"'; ++at) {
        if (!*at) {
            return "a text is between \" and \"";
        }
        if (texts_used >= TEXTS - 1) {
            return "the texts are too long";
        }
        texts[texts_used] = *at;
        ++texts_used;
    }
    ++at;
    texts[texts_used] = 0;
    ++texts_used;
    return NULL;
}

static char* read_action(struct rule* r)
{
    number = 0;
    value = 0;
    if (is("turnout")) {
        return read_turnout();
    }
    if (is("stop")) {
        kind = STOP;
        return NULL;
    }
    if (is("show")) {
        kind = SHOW;
        return read_text(r);
    }
    return "an action is turnout, stop or show";
}

/* A time as tenths of a second, or 0 when it is none. */
static unsigned read_time(void)
{
    char* dot;
    unsigned n, tenths = 0;

    next_word();
    dot = strchr(word, '.');
    if (dot) {
        *dot = 0;
        tenths = value_of(dot + 1);
        if (tenths > 9 || dot[2]) {
            return 0;
        }
    }
    n = value_of(word);
    if (n > 60) {
        return 0;
    }
    n = n * 10 + tenths;
    return n > 600 ? 0 : n;
}

/* Add the rule of a line, if there is one. Returns what is wrong, or NULL. */
static char* parse(char* s)
{
    static char no_time[] = "a time is 0.1 to 60 seconds";
    struct rule* r = &rules[rule_count];
    char* wrong;

    at = s;
    next_word();
    if (word[0] == 0 || word[0] == '#') {
        return NULL;
    }
    if (rule_count == RULES) {
        return "there are more than 64 rules";
    }
    memset(r, 0, sizeof(struct rule));
    if (!is("when")) {
        return "a rule begins with when";
    }
    next_word();
    wrong = read_condition();
    if (wrong) {
        return wrong;
    }
    r->kind = kind;
    r->number = number;
    r->value = value;
    next_word();
    if (!is("then")) {
        return "after the condition comes then";
    }
    next_word();
    wrong = read_action(r);
    if (wrong) {
        return wrong;
    }
    r->act = kind;
    r->to = number;
    r->set = value;
    r->line = rule_line;
    next_word();
    if (is("after")) {
        r->after = read_time();
        if (!r->after) {
            return no_time;
        }
        next_word();
    }
    if (word[0]) {
        return "nothing can follow the action";
    }
    ++rule_count;
    return NULL;
}

/* Read a file. Returns what is wrong, with the line in rule_line, which is 0 when
 * the file cannot be read. */
static char* read_rules(char* path)
{
    static char line[LINE + 2];
    FILE* f = fopen(path, "r");
    char* wrong = NULL;

    rule_line = 0;
    if (!f) {
        return "cannot open";
    }
    while (!wrong && fgets(line, LINE + 2, f)) {
        ++rule_line;
        wrong = strlen(line) > LINE ? "a line has up to 120 characters" : parse(line);
    }
    fclose(f);
    return wrong;
}

/* ---- carrying out ---- */

/* Switch a rule off that is carried out for the eighth time within ten seconds. */
static void count_time(struct rule* r)
{
    long* t = times[r - rules];

    t[r->next] = now;
    r->next = (r->next + 1) & (TIMES - 1);
    if (r->fired < TIMES) {
        ++r->fired;
    }
    if (r->fired == TIMES && now - t[r->next] <= CIRCLE) {
        r->off = 1;
        report(TRIPPED, 0, r->line, 0);
    }
}

/* Carry out the rules for something that has changed. */
static void set_off(unsigned char kind, unsigned number, unsigned char value)
{
    struct rule* r;
    struct rule* end = rules + rule_count;

    if (!rules_on) {
        return;
    }
    for (r = rules; r < end; ++r) {
        if (r->kind == kind && r->number == number && r->value == value && !r->off) {
            count_time(r);
            if (r->after) {
                wait_for(r->act, r->to, r->set, r->text, r->after * TENTH);
            } else {
                act(r->act, r->to, r->set, r->text);
            }
        }
    }
}

/* The key that stops everything. The trains come first. */
static void halt(void)
{
    rules_on = 0;
    act(STOP, 0, 0, NULL);
    drop_waits();
}

/* The one that has the rules go on, those too that went in circles. */
static void go_on(void)
{
    struct rule* r;

    rules_on = 1;
    for (r = rules; r < rules + RULES; ++r) {
        r->off = 0;
        r->fired = 0;
        r->next = 0;
    }
}
