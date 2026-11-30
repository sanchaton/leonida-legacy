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

`LEONIDA_POOL_HONEST_ROOM_MIN_KB` (a plain number of KiB, 64 at least; read only with the switch on) sets the
narrowest free range that counts. Under 4 MiB, each range counts only the 64 KiB-aligned bytes in it, the piece most
textures take, so holes a texture can fill count as room while resting pieces and slivers still do not. Unset, the
figure is the 4 MiB one above. The reason: the room figure also gates the whole texture pass (`draw.rs`, new slots
are held about 4 s when it says no room), and that gate does not know a texture's size, so with only 4 MiB ranges it
held back small textures that would have fit in existing holes at no extra card memory.

Not measured: no run with the switch on yet on an 8 GB card. One A/B on a 16 GB card (RTX 4080 SUPER, `base`) gave
about 1 GB less card memory with the switch, and the gate closed in 17 % of samples against 9 %.
 The 4 MiB threshold is a choice, not a measurement (the census line
calls ranges of 1 MiB and more wide). Counting the ranges walks every free range of the texture blocks under
their lock, once per room test and per sweep.
