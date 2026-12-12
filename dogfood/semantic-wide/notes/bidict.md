# bidict 6e4b00f (Python, 2k lines) — 6/10 on 24b7326; 171cd09 same

Every class here has a subscripted base (`BidictBase(BidirectionalMapping[KT, VT])`,
`MutableBidict(BidictBase[KT, VT], ...)`, `OrderedBidictBase(BidictBase[KT, VT])`), so P33 cuts every link from a subclass
to `BidictBase`. All four misses come from that.

| q | api | query | answer | verdict |
|---|---|---|---|---|
| q1 | callers | BidictBase._dedup (535) | _base 690 | **wrong, P33**: misses `self._dedup` at _bidict.py:128 (MutableBidict) |
| q2 | callers | BidictBase._write (585) | 692 (`write = self._write; write(...)`), microbenchmarks.py:576 | **wrong, P33**: misses `super()._write` at _orderedbase.py:280 and `self._write` at _bidict.py:133 |
| q3 | callers | BidictBase._init_from (718) | 667, 670, 676, 715 | **wrong, P33**: misses `super()._init_from` at _orderedbase.py:261 |
| q4 | sources | `newkey` at 629 | param 585, 609 | right |
| q5 | sources | `on_dup` at 690 | param 644, 662 | right |
| q6 | sources | `arg` at 689 | param 640, 685 | right |
| q7 | uses | `oldkey` (555) | 557, 559, 583 | right |
| q8 | def | `iteritems` at 689 | _iter.py:23 | right |
| q9 | callees | BidictBase._update | _init_from x3, _dedup, _write (through the `write` alias), iteritems x2 | right |
| q10 | callers | BidictBase._update (638) | 368, 737 | **wrong, P33 + P23**: misses _bidict.py 191, 195, 203 (P33) and 745 `new = self.__class__(other); new._update(...)` (P23) |

ENTRY: 2 script mains. Fine.
