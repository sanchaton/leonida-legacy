# Texture room counts only usable pool space (`LEONIDA_POOL_HONEST_ROOM=1`)

The texture queue's room test (`resource::room`) and the idle sweep (`resource::let_go_idle`) take the card's
memory in use and subtract the free part of the texture blocks (`pool::texture_room`), as memory new textures
would take before any more is allocated. That part was every block byte no texture holds: pieces given back count
at once, while they still rest 2.5 s, and so do holes too small for most textures. A block goes back to the system
only once it is wholly empty, so none of those bytes lower what the system counts. The pool census of 2026-11-27
(RTX 4070 Laptop, 8 GiB, Series S profile, in `pool.rs` at `stats_on`) found 1,260 MB free in
1,655 ranges with no block empty. The tests then see room where there is none. On an RTX 5060 Laptop 8 GB (`base`, Series X) main
used about 7.8 GB of the card against a budget of about 7.1 GB, where main before the pool used about 6.7 GB; this
is one likely cause among others, not a measured one.

`LEONIDA_POOL_HONEST_ROOM=1` counts only free ranges of 4 MiB and more: empty blocks whole, resting pieces and
small holes not at all. Only the value `1` turns it on; it is off by default, and off changes nothing. The room
log lines (`room_terms`, the held-levels line) show the same number as the tests.

Not measured: no run with the switch on yet. The 4 MiB threshold is a choice, not a measurement (the census line
calls ranges of 1 MiB and more wide). Counting the ranges walks every free range of the texture blocks under
their lock, once per room test and per sweep.
