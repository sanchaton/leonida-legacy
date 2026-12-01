# A switch for the texture queue's floor on small cards

`LEONIDA_TEXTURE_FLOOR_MB=<n>` (`crates/leonida-gpu/src/resource.rs`, `texture_floor_asked`). Unset, the
texture queue behaves exactly as before.

## Why

The texture queue (`resource::room`) makes host copies of textures the title fills with no room test up to a
floor, `min(2 GiB, budget / 4)`, and only past it weighs the card's use, with the room kept for render
targets and card copies of title buffers, against its line. On an 8 GB card the floor is about a quarter of
the budget, which can hold every such texture the title fills, so none is weighed against the budget even
while the card is full. With the switch the floor is `n` MiB (0: no floor, at most 8,192), and textures
beyond it are weighed against the line as on bigger cards.

When the adapter reports no budget, `room` falls back to its own 4 GiB limit after the floor: a floor at or
under 4 GiB (0 included) changes nothing there, and a higher one raises the limit.

No estimate of the gain is given here: it needs a run with the switch (below).

## Not done here

It does not touch P-11 (residency priorities and the budget line, #124), the pool's room
(`LEONIDA_POOL_HONEST_ROOM`) or `LEONIDA_TEXTURE_BUDGET_MB`, which replaces the whole room rule.

## Not measured

No run yet. To measure on an 8 GB card: dedicated and shared GPU memory at the first world frame and in the
second half of the run, passes refused by the texture queue, and the frame time, with the switch unset and
at a few values under the default floor. A floor too low may leave textures late or blurry while the world loads; it frees nothing the card
still reads, it only makes fewer copies.
