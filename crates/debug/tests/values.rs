//! Variables and their values, without a session (ADR 0191).
mod common;

use common::*;
use six_debug::Go;

const KINDS: &str = "#include <stdlib.h>
struct node { char tag; struct node* next; int v[3]; };
union num { long l; unsigned char low; };
struct opaque;
struct node first;
struct opaque* hidden;
unsigned char bytes[200];
static unsigned count = 60000;
int twice(int n) { return 2 * n; }
int show(char a, long b, struct node by)
{
    static int calls = 3;
    int n = -3;
    char c = 65;
    signed char sc = -2;
    unsigned long ul = 4000000000UL;
    char* s = \"hi\\n\\\"\";
    char* none = 0;
    char word[8] = \"abc\";
    char many[100];
    int grid[2][3] = { { 1, 2, 3 }, { 4, 5, 6 } };
    struct node here;
    struct node* p = &here;
    union num u;
    int (*f)(int) = twice;
    void* v = p;

    here.tag = 'x';
    here.next = &first;
    here.v[0] = 7; here.v[1] = 8; here.v[2] = 9;
    first.tag = 1;
    first.next = 0;
    u.l = 258;
    many[99] = 5;
    ++calls;
    return f(n) + *none + ul + s[0] + sc + c + grid[0][0] + word[0] + (v != 0);
}
int main(void)
{
    struct node a;
    a.tag = 'q'; a.next = 0; a.v[0] = 0; a.v[1] = 0; a.v[2] = 11;
    bytes[2] = 9;
    hidden = (struct opaque*)&first;
    return show(97, -70000L, a);
}
";

fn at_line(source: &str, line: usize) -> Run {
    let mut run = Run::c(source);
    run.debug.stop_at(run.main(), line).unwrap();
    assert_ne!(run.go(Go::On), "end");
    run
}

impl Run {
    fn print(&self, text: &str) -> String {
        let print = self.debug.print(&self.computer.cpu.core, 0, text);
        print.unwrap_or_else(|err| format!("error: {err}"))
    }
}

#[test]
fn values_of_each_type() {
    let run = at_line(KINDS, 36);
    for (text, want) in [
        ("a", "97 'a'"),
        ("b", "-70000"),
        ("by.tag", "113 'q'"),
        ("by.v[2]", "11"),
        ("calls", "4"),
        ("n", "-3"),
        ("c", "65 'A'"),
        ("sc", "-2"),
        ("ul", "4000000000"),
        ("none", "$0000"),
        ("word", "\"abc\""),
        ("word[1]", "98 'b'"),
        ("many[99]", "5"),
        ("grid", "{{1, 2, 3}, {4, 5, 6}}"),
        ("grid[1][2]", "6"),
        ("*grid[1]", "4"),
        ("u", "{l = 258, low = 2}"),
        ("p->tag", "120 'x'"),
        ("(*p).v", "{7, 8, 9}"),
        ("p->next->tag", "1"),
        ("p->next->next", "$0000"),
        ("*p->next", "{tag = 1, next = $0000, v = {0, 0, 0}}"),
        (" p -> v [ 1 ] ", "8"),
        ("p->v[u.low]", "9"),
        ("*s", "104 'h'"),
        ("s[1]", "105 'i'"),
        ("*&n", "-3"),
        ("count", "60000"),
        ("first.v[0]", "0"),
    ] {
        assert_eq!(run.print(text), want, "{text}");
    }
    let address = |text: &str| run.print(text)[..5].to_owned();
    assert_eq!(address("p"), address("&here"));
    assert_eq!(address("v"), address("&here.tag"));
    assert_eq!(address("p->next"), address("&first"));
    assert_eq!(&run.print("s")[5..], " \"hi\\n\\\"\"");
    assert_eq!(&run.print("f")[5..], " twice");
}

#[test]
fn what_is_long_is_cut() {
    let run = at_line(KINDS, 36);
    let bytes = run.print("bytes");
    assert!(bytes.starts_with("{0, 0, 9, 0, "), "{bytes}");
    assert!(bytes.ends_with(", ...}"), "{bytes}");
    assert!(bytes.len() < 210);
}

#[test]
fn what_cannot_be_shown() {
    let run = at_line(KINDS, 36);
    for (text, want) in [
        ("nobody", "no variable nobody here"),
        ("*none", "none is a null pointer"),
        ("none[3]", "none is a null pointer"),
        ("p->next->next->tag", "p->next->next is a null pointer"),
        ("*n", "n is no pointer"),
        ("n[1]", "n is no array or pointer"),
        ("n.x", "n is no struct or union"),
        ("n->x", "n is no pointer"),
        ("by.nothing", "by has no member nothing"),
        ("*v", "v points to void"),
        ("*hidden", "hidden points to a type that is not defined"),
        ("&&n", "&n has no address"),
        ("", "a name is missing"),
        ("n +", "cannot read +"),
        ("(n", "cannot read the end, a ) is missing"),
        ("word[1", "cannot read the end, a ] is missing"),
        ("word[s]", "s is no number"),
        ("5", "cannot read 5"),
    ] {
        assert_eq!(run.print(text), format!("error: {want}"), "{text}");
    }
}

const BLOCKS: &str = "int n = 1;
int deep(int n)
{
    if (n) {
        struct a { int x; } one;
        int n = 5;
        one.x = n;
        {
            long n = 6;
            one.x = n;
        }
        one.x = 7;
    }
    {
        struct b { char c, d; } two;
        two.c = 8; two.d = 9;
        n = two.c;
    }
    for (int i = 3; i < 4; ++i)
        n = i;
    return n;
}
int main(void)
{
    deep(2);
    return n;
}
";

#[test]
fn a_name_is_that_of_its_block() {
    let mut run = at_line(BLOCKS, 7);
    assert_eq!(run.print("n"), "5");
    let mut stop = |line: usize| {
        run.debug.stop_at(run.main(), line).unwrap();
        run.go(Go::On);
        ["n", "one", "two", "i"]
            .map(|name| run.print(name))
            .join("; ")
    };
    let none = |name: &str| format!("error: no variable {name} here");
    let (one, two, i) = (none("one"), none("two"), none("i"));
    assert_eq!(stop(10), format!("6; {{x = 5}}; {two}; {i}"));
    assert_eq!(stop(12), format!("5; {{x = 6}}; {two}; {i}"));
    // The number of the struct is that of the one before.
    assert_eq!(stop(17), format!("2; {one}; {{c = 8, d = 9}}; {i}"));
    assert_eq!(stop(20), format!("8; {one}; {two}; 3"));
    assert_eq!(stop(21), format!("3; {one}; {two}; {i}"));
    assert_eq!(stop(26), format!("1; {one}; {two}; {i}"));
}

/// A pointer to a struct that is defined later, with the number of a struct in
/// an earlier block.
#[test]
fn a_struct_may_be_defined_behind_its_use() {
    let source = "int f(void)
{
    struct a { int x; } one;
    one.x = 1;
    return one.x;
}
struct late* p;
int g(struct late* q)
{
    return q != 0;
}
struct late { char y; };
struct late it;
int main(void)
{
    it.y = 4;
    p = &it;
    f();
    return g(p);
}
";
    let run = at_line(source, 10);
    assert_eq!(run.print("*q"), "{y = 4}");
    assert_eq!(run.print("*p"), "{y = 4}");
}

#[test]
fn each_call_has_its_own() {
    let source = "int down(int n)
{
    if (n == 0)
        return 0;
    return down(n - 1);
}
int main(void)
{
    int top = 3;
    return down(top);
}
";
    let run = at_line(source, 4);
    let core = &run.computer.cpu.core;
    let of = |call: usize, name: &str| run.debug.print(core, call, name).unwrap();
    assert_eq!([0, 1, 2, 3].map(|call| of(call, "n")), ["0", "1", "2", "3"]);
    assert_eq!(of(4, "top"), "3");
    assert_eq!(run.debug.describe_call(core, 1), "down(n = 1)");
    assert_eq!(run.debug.describe_call(core, 4), "main()");
    assert!(run.debug.print(core, 0, "top").is_err());
}

/// What an editor shows: names, values and types, one level at a time.
#[test]
fn variables_open_one_level_at_a_time() {
    let run = at_line(KINDS, 36);
    let core = &run.computer.cpu.core;
    let locals = run.debug.variables(core, 0);
    let names: Vec<_> = locals.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names[..5], ["a", "b", "by", "calls", "n"]);
    let find = |name: &str| {
        locals
            .iter()
            .find(|(own, _)| own == name)
            .unwrap()
            .1
            .clone()
    };
    let of = |value: &_| {
        let parts = run.debug.parts(core, value);
        let parts = parts.iter().map(|(name, part)| {
            format!(
                "{name}: {} = {}",
                run.debug.type_name(part),
                run.debug.text(core, part, 100)
            )
        });
        parts.collect::<Vec<_>>().join("; ")
    };
    assert_eq!(
        of(&find("grid")),
        "[0]: int[3] = {1, 2, 3}; [1]: int[3] = {4, 5, 6}"
    );
    let first = "tag: char = 1; next: struct node* = $0000; v: int[3] = {0, 0, 0}";
    let p = find("p");
    assert_eq!(run.debug.type_name(&p), "struct node*");
    let next = run.debug.parts(core, &p).remove(1).1;
    assert_eq!(of(&next), first);
    assert_eq!(of(&find("n")), "");
    assert_eq!(of(&find("none")), "");
    assert_eq!(run.debug.type_name(&find("u")), "union num");
    assert_eq!(run.debug.type_name(&find("f")), "int()*");
    let globals = run.debug.globals();
    let names: Vec<_> = globals.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["first", "hidden", "bytes", "count"]);
}

const REGISTERS: &str = "int inner(register char* s, int n)
{
    register int i = 40;
    register unsigned char c = 7;
    while (*s) { ++s; ++i; }
    return i + c + n;
}
int plain(int n)
{
    return inner(\"ab\", n);
}
int main(void)
{
    register int i = 3;
    register int j = -4;
    register unsigned char k = 200;
    register int m = 9;
    i = i + plain(j);
    return i + k + m;
}
";

/// What a caller has in zero page is in the frame of the first function that
/// saved it (ADR 0203).
#[test]
fn register_variables_have_the_value_of_their_call() {
    let run = at_line(REGISTERS, 6);
    let core = &run.computer.cpu.core;
    let of = |call: usize, name: &str| run.debug.print(core, call, name).unwrap();
    assert_eq!([of(0, "i"), of(0, "c")], ["42", "7"]);
    assert_eq!(
        ["i", "j", "k", "m"].map(|name| of(2, name)),
        ["3", "-4", "200", "9"]
    );
    let inner = run.debug.describe_call(core, 0);
    assert!(inner.starts_with("inner(s = $"), "{inner}");
    assert!(inner.ends_with(" \"\", n = -4)"), "{inner}");
    assert_eq!(run.debug.describe_call(core, 1), "plain(n = -4)");
}
