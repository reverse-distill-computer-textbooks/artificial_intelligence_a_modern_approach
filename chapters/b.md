# B · Notes on Languages and Algorithms

## B.1 Giving a syntax with BNF

A grammar distinguishes literal terminals from named nonterminals. For a small workshop command language, Order ::= "sort" Bin and Bin ::= "red" 

## B.2 Presenting an algorithm without implementation clutter

Declare inputs, outputs, assumptions, loop bounds, and tie handling. An abstract queue should have an explicit removal order when that order affects correctness or runtime. Pseudocode is meant to communicate behavior; it is not a promise about language types or side effects.

## B.3 Using companion material reproducibly

Begin with the authors’ companion index and pin the revision of any downloaded example. Keep dependencies and expected outputs in a README and build an independent check rather than trusting example output as an oracle.

## Original practice check

A pseudocode loop takes “the best item” from a collection. What two details make an implementation faithful?

**Answer:** Specify the priority and tie rule, and the collection operation (including whether it removes the chosen item). Without both, results or termination can change across implementations.

[Edition and section-order reference: AIMA 4th US edition](https://aima.cs.berkeley.edu/contents.html)
