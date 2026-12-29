# The video: 2 minutes 45 seconds

Judges score the technology only, so the screen shows it working for most of the time. 3 minutes is the limit.

## Before recording

- Two terminals side by side, font size 18 or more, dark background. Left: the test. Right: `lab/show`.
- On the lab's server, in both: `export PATH=$HOME/lab/bin:$HOME/bin:$PATH; eval "$(cluster env)"`
- Every test needs a minute or two to make its machines. Record all of it and cut that part out. **Never cut between the notice and the end**: the countdown has to run through.
- Do a whole round without recording first.

## The script

| Time | On the screen | What you say |
|---|---|---|
| 0:00 | `lab/show`: 22 green squares on `w0` | "These are 22 running virtual machines on one server. Every one of them has something in memory that is nowhere else. It is a spot server: it costs much less, but the cloud can take it back, and then you have as little as 30 seconds." |
| 0:15 | Left: `gate drain 30`. The countdown begins | "This is what virtax does today. Drain moves two machines every five seconds. It was made for upkeep, not for a deadline." |
| 0:40 | `w0 is gone`, ten red squares, `12 of 22 saved` | "The server is really killed here. Twelve made it. Ten lost everything they had in memory." |
| 0:50 | Left: `gate agent 30`. The countdown begins | "The same again with bozo. Its agent on the server hears the notice by itself. It moves machines live while there is time, and measures how fast that goes." |
| 1:10 | `w0` is empty, `22 of 22 saved` | "Everything it cannot move in time, it hibernates into the shared pool, and another server wakes it. All 22 are running, with their memory. The test checks a secret in each one." |
| 1:25 | The table from the README: 5 machines, slow network | "But what if a server holds more than 30 seconds can save? Here are five machines with five gigabytes, on a slow network. In 30 seconds, one of them fits." |
| 1:40 | The agent's log: `saved 790 MiB … ahead` | "So bozo does not wait for the notice. Virtax's kernel module knows, to the page, what each machine has not saved. When that would not fit any more, bozo saves some of it ahead of time." |
| 2:00 | The same table, the row with 5 and 5 | "With this guard, five of five survive. Without it, one at best. With virtax's own drain, none. And if it cannot keep a server safe, it says so now, and not when it is too late." |
| 2:15 | `src/rescue.rs`, then `cargo test` | "The hard part is that a live move cannot be taken back. So bozo begins one only if there is still time to save everything after it fails. Two thousand random rescues test that rule." |
| 2:30 | The README's section "What it does not do" | "We ran it on real EC2 servers too. We found a fault there that stops virtax machines, and reported it with a workaround. What bozo cannot do is in the README. Thank you." |

## Commands

```sh
gate drain 30                                                  # 12 of 22
READY_FOR=120s SAVE_RATE=400 agents up; gate agent 30          # 22 of 22
# The slow network takes about 4 minutes. Record only the agent's log and the result.
READY_FOR=30s agents up; SLOW=400mbit MEMORY_MIB=1200 WAIT=160 gate agent 30 5 900
```

## Check before handing in

- The numbers said are the README's, and the README's are in `results/`.
- No key, no address of a real server and no account number is on the screen.
- It plays without signing in anywhere, for example as an unlisted YouTube video.
