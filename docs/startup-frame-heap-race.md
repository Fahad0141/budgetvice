# The game closes about five seconds after a start

## What it looks like

Now and then the game closes by itself on the loading screen, about five seconds after it is started. Starting it again usually works. The log ends with

```
first-chance exception 0x80000003 at victory-ivb-b99f876b74d4a77f.dll+0x31f50
```

## Cause

A race between two of the title's threads.

- The loading screen records on its own thread. It binds its first global table two to three seconds before the thread that starts the title lays out the frame heaps. This order was the same in every start that was logged.
- The bind calls the function at title+0x4E310F0, which writes the view's constants into the table. It returns having done nothing while the view's flag is not set, which is the usual case that early.
- When the flag is already set, the function allocates from frame heap 1. That heap has no size yet, so the allocator stops the title with an `int3` at title+0x31F50.

## Change

`view_constants_written` in `apps/larp/src/hooks.rs` stands in for the function at title+0x4E310F0. While the title's own byte at title+0x77AE170 says the frame heaps are not laid out, a call that would allocate from them returns having done nothing, as the usual call does. Nothing waits. Once the byte is set, every call goes to the title's function.

If the hook cannot be placed, the log has a warning that the title may stop about five seconds after a start.

## Measurements

GTX 1080 Ti, 16-core processor, driver 582.66. One test build, with the fix switched on or off; each start was closed after 15 seconds.

| Test | Without the fix: stopped | With the fix: stopped |
|---|---|---|
| View's flag set early on purpose | 10 of 10 | 0 of 10 |
| Ordinary starts | 1 of 60 | 0 of 60 |

The forced stops have the same exception, address and calls as the ones that happen by themselves. In the ordinary start that stopped, the test build logged that the flag was already set at that first call. One stop in 120 ordinary starts is too few to show a difference by itself; the forced test is the evidence for the fix.

One ordinary start on each side was still loading when it was closed at 15 seconds, and is not counted as stopped.

Clean release builds were then taken into the game world for 60 seconds a start, with the lighting split off:

| Build | Starts | Failures | No sun | Mean frame time |
|---|---|---|---|---|
| Earlier build without the fix | 8 | 0 | 0 | 27.95 ms |
| The same version with the fix | 8 | 0 | 0 | 28.04 ms |
| This branch | 8 | 0 | 0 | 27.85 ms |
