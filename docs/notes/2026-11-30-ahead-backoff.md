# The thread that makes buffers ahead rests when making fails (experimental, off by default)

## What it changes

`LEONIDA_AHEAD_BACKOFF=1` makes the `leonida-ahead` thread (`crate::ahead`, the store of 64 KiB
buffers made before the title asks for them) sleep after a round in which it wanted buffers and
made none: 50 ms, doubled after each such round in a row, at most 2 s, and back to no rest once
one is made. Any other value, or none, leaves it as before: it asks again at once.

While buffers are made, nothing changes: the thread rests only after a round that made nothing.

## Why

The store wants buffers until it holds `LEONIDA_BUFFERS_AHEAD` of each kind. Its card side stops
at seven tenths of the card's budget; its side in the PC's memory has no such look. When the
system-memory segment the card uses is full, every making fails with 0x8007000E and the thread
loops without a pause, each time a call into the driver.

One local `nvidia-swap` run on an RTX 5060 Laptop 8 GB with 16 GB of RAM (Series X, 2026-11-28)
logged 1,507 failed makings of 64 KiB buffers the CPU maps, 150 to 330 a second for six seconds,
among some 19,800 out-of-memory warnings. The device was removed (0x887A0006) three seconds later.
The log does not say which thread made each one. This thread is the only one that asks again after
a failure without a pause, so it is the most likely source.

## What it does not do

It is not shown to stop the device loss. The memory ran out first, and that comes from what the
profile puts on the card and in shared memory (card copies of title buffers held about 1.19 GB of
a 1.28 GB limit, and the card stood up to 369 MB over its budget in the runs that failed). The
switch takes away one source of load on the driver while that happens. Unmeasured in the game.

Tests: `ahead::tests` (the rest after each failed round).
