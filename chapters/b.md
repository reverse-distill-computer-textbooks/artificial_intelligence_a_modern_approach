# B · Notes on Languages and Algorithms

**Learning outcomes.** After this appendix you should be able to:

- read and write grammars in Backus–Naur form (terminals, nonterminals, start symbol, rules), derive strings and draw parse trees;
- recognise an ambiguous grammar and rewrite it to encode precedence and associativity;
- read the book’s pseudocode conventions (persistent variables, assignment vs equality, indentation, loops, functions as values, queues) and translate pseudocode faithfully into a real language;
- use companion code reproducibly.

## B.1 Giving a syntax with BNF

A **formal language** is a set of strings. A **grammar** specifies it with rules. **Backus–Naur form (BNF)** has four parts:

- **terminal symbols**: the literal symbols or words that appear in the strings (e.g. digits, `+`, `sort`);
- **nonterminal symbols**: names for categories of substrings (e.g. Expr, Digit);
- a **start symbol**: the nonterminal denoting complete strings of the language;
- **rewrite rules** (productions) of the form LHS → RHS, with a single nonterminal on the left; `|` separates alternatives.

The book uses BNF chiefly to define the syntax of logics (propositional logic in Chapter 7, first-order logic in Chapter 8) and of planning languages. A small workshop command language:

```text
Order → "sort" Bin
Bin   → "red" | "blue" | "green"
```

Its language is exactly {sort red, sort blue, sort green}. A grammar for arithmetic expressions:

```text
Expr     → Expr Operator Expr | "(" Expr ")" | Number
Number   → Digit | Number Digit
Digit    → "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9"
Operator → "+" | "−" | "×" | "÷"
```

Note the recursion: Number → Number Digit allows numbers of any length. A **derivation** rewrites the start symbol step by step until only terminals remain; the **parse tree** records which rule expanded each nonterminal. The meaning of an expression is computed from its parse tree.

**Ambiguity.** A grammar is **ambiguous** if some string has two parse trees. With the grammar above, `2 + 3 × 4` can group as 2 + (3 × 4) = 14 or (2 + 3) × 4 = 20. Fixes: add parentheses to the string, state precedence rules separately (the book does this for logical connectives: ¬ binds tighter than ∧, then ∨, then ⇒, then ⇔), or encode precedence in the grammar with one nonterminal per level:

```text
Expr   → Expr "+" Term | Expr "−" Term | Term          (lowest precedence, left-associative)
Term   → Term "×" Factor | Term "÷" Factor | Factor
Factor → Number | "(" Expr ")"                          (highest precedence)
```

Now `2 + 3 × 4` has one tree: Expr → Expr + Term, and the Term covers `3 × 4`. Left recursion (Expr → Expr "−" Term) makes `8 − 3 − 2` mean (8 − 3) − 2 = 3.

(Companion note: **EBNF** adds shorthand such as `{ X }` for zero or more repetitions and `[ X ]` for optional parts; BNF can express the same languages with extra nonterminals.)

## B.2 Presenting an algorithm without implementation clutter

The book’s pseudocode is meant to communicate behaviour; it is not a promise about language types or side effects. Conventions worth knowing:

- **Function headers** name inputs and their meaning (`function NAME(problem) returns a solution or failure`); `failure` is a distinguished return value.
- **Assignment** is written `x ← value`; `=` is an equality *test*, not assignment.
- **Persistent variables** (declared as `persistent:`) keep their values between calls of the function, like static variables or object fields; agent programs use them to remember percept history or a model of the world.
- **Indentation** shows block structure (no `begin/end` or braces).
- **Loops**: `for each x in collection do`, `while condition do`, `loop do` (until a `return`).
- **Functions as values**: a function can be passed as an argument (e.g. a heuristic h or an evaluation function f to a best-first search).
- **Destructuring assignment**: `x, y ← pair` binds both parts.
- **Collections**: lists written [x, y, z]; queues with operations IS-EMPTY(queue), POP(queue) (remove and return the first element), TOP(queue) (return it without removing), ADD(element, queue). Whether the queue is FIFO, LIFO (a stack) or a **priority queue** (ordered by a function f) is part of the algorithm and changes its behaviour.
- (Companion caution: check whether the pseudocode indexes arrays from 1 or 0 before translating; off-by-one errors are the most common translation bug.)

To translate faithfully, declare inputs, outputs, assumptions, loop bounds and **tie handling**. An abstract queue needs an explicit removal order when that order affects correctness or runtime (e.g. best-first search with equal f values can return different, equally cheap solutions depending on ties, and a LIFO frontier turns breadth-first into depth-first search).

## B.3 Using companion material reproducibly

The authors maintain online material at the site linked below: implementations of the book’s algorithms in several programming languages, exercises, and resources for teaching. Begin with the authors’ companion index and pin the revision of any downloaded example. Keep dependencies and expected outputs in a README and build an independent check rather than trusting example output as an oracle (this repository’s labs, for instance, compare A* against an independent Bellman–Ford computation).

## Worked examples

### Example 1: derivation and parse with the precedence grammar

Derive `2 + 3 × 4` (leftmost derivation):

```text
Expr ⇒ Expr + Term ⇒ Term + Term ⇒ Factor + Term ⇒ 2 + Term
     ⇒ 2 + Term × Factor ⇒ 2 + Factor × Factor ⇒ 2 + 3 × Factor ⇒ 2 + 3 × 4
```

The multiplication sits under one Term node, so it is evaluated first: 2 + 12 = 14. A recursive-descent parser follows the grammar directly, one function per nonterminal (the left recursion is turned into a loop, which keeps left associativity):

```python
import re

def tokenize(s):
    return re.findall(r"\d+|[-+*/()]", s)

def parse_expr(t, i):                  # Expr -> Term { (+|-) Term }
    v, i = parse_term(t, i)
    while i < len(t) and t[i] in "+-":
        op = t[i]
        w, i = parse_term(t, i + 1)
        v = v + w if op == "+" else v - w
    return v, i

def parse_term(t, i):                  # Term -> Factor { (*|/) Factor }
    v, i = parse_factor(t, i)
    while i < len(t) and t[i] in "*/":
        op = t[i]
        w, i = parse_factor(t, i + 1)
        v = v * w if op == "*" else v / w
    return v, i

def parse_factor(t, i):                # Factor -> Number | ( Expr )
    if t[i] == "(":
        v, i = parse_expr(t, i + 1)
        if t[i] != ")":
            raise SyntaxError("expected )")
        return v, i + 1
    if t[i].isdigit():
        return int(t[i]), i + 1
    raise SyntaxError("unexpected " + t[i])

def evaluate(s):
    t = tokenize(s)
    v, i = parse_expr(t, 0)
    if i != len(t):
        raise SyntaxError("trailing input")
    return v

for s in ["2+3*4", "(2+3)*4", "8-3-2"]:
    print(s, "=", evaluate(s))
```

Expected output:

```text
2+3*4 = 14
(2+3)*4 = 20
8-3-2 = 3
```

### Example 2: translating pseudocode with a persistent variable

Pseudocode (original, in the book’s style):

```text
function COUNTING-AGENT(percept) returns an action
    persistent: count, a number, initially 0
    if percept = Dirty then
        count ← count + 1
        return Suck
    if count is even then return Right else return Left
```

Python has no `persistent` keyword; a closure (or an object field) gives the same semantics:

```python
def make_counting_agent():
    count = 0                      # persistent: survives between calls
    def agent(percept):
        nonlocal count
        if percept == "dirty":
            count += 1
            return "Suck"
        return "Right" if count % 2 == 0 else "Left"
    return agent

agent = make_counting_agent()
print([agent(p) for p in ["clean", "dirty", "clean", "dirty", "clean"]])
```

Output: `['Right', 'Suck', 'Left', 'Suck', 'Right']`. If `count` were an ordinary local variable reset on each call, the agent would always answer Right after a clean percept: the translation would be wrong although it runs.

## Common mistakes and exam traps

- Confusing terminals (literal symbols) with nonterminals (categories); only nonterminals appear on the left of a rule.
- Believing an ambiguous grammar is “wrong”: it defines the language correctly but not a unique structure, so meaning needs separate precedence rules.
- Reading `=` in pseudocode as assignment (it is a test; `←` assigns).
- Translating a persistent variable as a local one.
- Ignoring the queue discipline or tie rule, which changes which solution, or whether any, is found.

## Summary / cheat sheet

- BNF: terminals, nonterminals, start symbol, rules LHS → RHS with `|` for alternatives; recursion gives unbounded strings.
- Ambiguity = two parse trees; fix with parentheses, precedence rules, or layered nonterminals (Expr/Term/Factor); left recursion ⇒ left associativity.
- Pseudocode: `←` assigns, `=` tests; `persistent:` keeps state across calls; indentation = blocks; functions as values; destructuring; queues with IS-EMPTY, POP, TOP, ADD and a stated order.
- Companion code: pin versions, record expected outputs, check independently.

## Practice problems

**1.** Write a BNF grammar for nonempty binary numerals with no leading zeros (allowing the single numeral 0).

**Solution.**

```text
Numeral → "0" | "1" Rest
Rest    → ε | Bit Rest
Bit     → "0" | "1"
```

(ε is the empty string.) Every string starts with 1 unless it is exactly 0; Rest allows any number of further bits.

**2.** Using the ambiguous grammar Expr → Expr Operator Expr | Number, how many parse trees does `1 − 2 − 3` have, and what values do they give?

**Solution.** Two: (1 − 2) − 3 = −4 and 1 − (2 − 3) = 2. The layered grammar with left recursion gives only the first.

**3.** In the precedence grammar, give the leftmost derivation of `(2 + 3) × 4` and its value.

**Solution.** Expr ⇒ Term ⇒ Term × Factor ⇒ Factor × Factor ⇒ ( Expr ) × Factor ⇒ ( Expr + Term ) × Factor ⇒ ( Term + Term ) × Factor ⇒ ( Factor + Term ) × Factor ⇒ ( 2 + Term ) × Factor ⇒ ( 2 + Factor ) × Factor ⇒ ( 2 + 3 ) × Factor ⇒ ( 2 + 3 ) × 4. The parentheses force the sum into a Factor, so the value is 5 × 4 = 20.

**4.** Add a right-associative exponent operator `^` that binds tighter than × to the precedence grammar.

**Solution.** Insert a level between Term and Factor:

```text
Term  → Term "×" Power | Term "÷" Power | Power
Power → Factor "^" Power | Factor
```

Right recursion (Power → Factor ^ Power) makes 2 ^ 3 ^ 2 mean 2 ^ (3 ^ 2) = 512.

**5.** A pseudocode search uses `node ← POP(frontier)` and `ADD(child, frontier)`. Starting with frontier [A], A’s children are B, C (added in that order) and B’s children are D, E. Which node is expanded third if the frontier is FIFO, and which if it is LIFO?

**Solution.** FIFO: expand A (frontier [B, C]), then B (frontier [C, D, E]), then C. LIFO: expand A (stack B, C with C on top), then C (no children), then B. Third expansion: C for FIFO, B for LIFO; the D and E order differs too. The queue discipline is part of the algorithm.

**6.** In Example 2, what list is printed for the percepts dirty, dirty, clean, dirty, clean?

**Solution.** Suck (count 1), Suck (count 2), Right (2 is even), Suck (count 3), Left (3 is odd): `['Suck', 'Suck', 'Right', 'Suck', 'Left']`.

**7.** (Original check.) A pseudocode loop takes “the best item” from a collection. What two details make an implementation faithful?

**Solution.** Specify the priority and tie rule, and the collection operation (including whether it removes the chosen item). Without both, results or termination can change across implementations.

[Edition and section-order reference: AIMA 4th US edition](https://aima.cs.berkeley.edu/contents.html)
