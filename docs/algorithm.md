# Standard-hand forward/backward calculation

A standard-hand target consists of the required number of melds and one pair.
Let $H_t$ and $T_t$ denote the counts of tile type $t$ in the hand $H$
and target $T$, respectively. The distance counts the missing tiles:

$$
d(H,T) = \sum_t \max(T_t - H_t, 0)
$$

The replacement number is the minimum distance over all valid targets.
A tile type is necessary if at least one minimizing target needs more copies
than the hand contains. It is unnecessary if at least one minimizing target
needs fewer copies.

## Suit states

Divide the hand into honors, bamboo, circles, and characters. Each group has ten states
$(m,p)$, where $m \in \{0,1,2,3,4\}$ counts melds and $p \in \{0,1\}$ counts pairs.
State $m + 5p$ holds the minimum distance to a target with those counts.

A hash of the group's tile counts selects a pattern ID. Groups with identical
vectors of ten distances share an ID within the same dictionary. Their tile
masks can differ, so the algorithm keeps the original hashes for mask lookup.

## Forward pass

Merge honors with bamboo, then add circles, then characters. At each merge, split the
parent's melds and pair between the left and right children. The parent
distance is the minimum sum of child distances over all valid splits:

$$
D(m,p) =
\min_{\substack{0 \le i \le m \\ 0 \le j \le p}}
\left( L(i,j) + R(m-i,p-j) \right)
$$

For a fixed split, the children use disjoint tile types. Any left target
can be combined with any right target, and their distances add. Consequently,
each child of an optimal target must minimize the distance for its own state.

The two child pattern IDs select a row in a precomputed merge table.
The first two merges return pattern IDs for the combined distance vectors.
The final merge uses all nine ranks of the character suit in four-player mahjong
and only ranks 1 and 9 in three-player mahjong.
Each final row stores the five values $D(m,1)$.
Selecting the required meld count gives the replacement number.

## Backward pass

To find necessary or unnecessary tiles, trace the optimal splits through
the same rows in reverse order. For each parent state, the backward table
records every split whose child distances sum to the parent minimum.
Each entry packs two sets of child states into a `u32`. The low 16 bits
represent the left child and the high 16 bits represent the right child.
Within each set, bit $m + 5p$ denotes state $(m,p)$.

1. Read the final entry at $5 \cdot \text{row} + m$ for the required meld count.
2. At each intermediate merge, read $10 \cdot \text{row} + \text{state}$ for every requested
   parent state. Combine the entries with bitwise OR to retain all ties.
3. For each group, use its original hash to look up the requested tile masks
   for all selected states. Take the union of these masks across states and
   groups.

Each local mask includes the shortages or surpluses of every minimizing
target for that state. Keeping separate sets of left and right states
suffices because the result only records whether a tile occurs in any
optimal solution. The sets do not preserve which child states occur together.

State zero has distance zero because its target is empty. It still contributes
to the unnecessary mask whenever the group contains tiles. A distance of 14
can be finite, so it cannot unconditionally be treated as infinity.

## References

- [Cryolite/nyanten](https://github.com/Cryolite/nyanten)
- [Cryolite's algorithm article (Japanese)](https://qiita.com/Cryolite/items/2650ce76ffac925d7876)
