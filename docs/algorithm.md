# Standard-hand forward/backward calculation

## Definitions

A target $T$ consists of the required melds and one pair. For each tile type
$t$, let $H_t$ and $T_t$ be its counts in the hand and target. The distance
counts missing tiles:

$$
d(H,T) = \sum_t \max(T_t - H_t, 0)
$$

The **replacement number** is the minimum distance over all targets.
Among targets attaining this minimum, a tile type is:

- **Necessary** if $H_t < T_t$ for at least one target.
- **Unnecessary** if $H_t > T_t$ for at least one target.

## State representation

Divide the hand into honors, bamboo, circles, and characters.
Each group has ten states $(m,p)$ with $m \in \{0,1,2,3,4\}$ melds
and $p \in \{0,1\}$ pairs.

A pattern ID identifies the vector of minimum distances for these ten states.
Hands sharing a pattern can have different tile masks, so mask lookups
use the original tile counts.

## Forward pass

Merge honors with bamboo, then add circles, then characters.
For left and right distances $L$ and $R$, minimize over all splits of the
melds and pair:

$$
D(m,p) =
\min_{\substack{0 \le i \le m \\ 0 \le j \le p}}
\left( L(i,j) + R(m-i,p-j) \right)
$$

The two sides use disjoint tile types. For a fixed split, their targets
can therefore be chosen independently and their distances add.

Precomputed tables map pairs of pattern IDs to a merged pattern ID.
The final merge yields the replacement number $D(m,1)$ for the required
meld count $m$.

## Backward pass

Starting from $(m,1)$, trace the merges in reverse. For each state,
the backward table gives the child states from every split attaining
the minimum. Tied splits can contribute different tiles.

For each group, take the union of the necessary or unnecessary tile masks
over all reached states, then combine the groups. Only membership in the
union matters, so the two sides can be traced separately.

Include $(0,0)$ even though its distance is zero. Its target is empty,
so every tile in the group is unnecessary.

## References

- [Cryolite/nyanten](https://github.com/Cryolite/nyanten)
- [Cryolite's algorithm article (Japanese)](https://qiita.com/Cryolite/items/2650ce76ffac925d7876)
