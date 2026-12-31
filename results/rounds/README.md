# Killing the server again and again

`lab/rounds ROUNDS SEED`: every round makes a random mix of machines on `w0`, gives it a notice of 30, 45 or 60 s, and kills it at the deadline or the moment bozo calls it empty. Some rounds have full neighbours, a slow network, a machine that never stops writing, or machines that may only be hibernated. The same seed and number make the same round again. The nested lab, virtax 0.1.26.

| Rounds | bozo | Machines | Survived | Rounds with a loss |
|---|---|---|---|---|
| [Seed 1, 1 to 12](2026-12-29-first-12.jsonl), 29 December | before the changes below | 189 | 189 | none |
| [Seed 2, 1 to 5](2026-12-29-seed-2-first-5.jsonl), 29 December | before the changes below | 71 | 47 | **round 4: all 24** |
| [Seed 3, 1 to 4](2026-12-29-seed-3-first-4.jsonl), 29 December | with those changes | 49 | 47 | **round 3: 2 of 22** |
| [Six chosen hard rounds](2026-12-29-six-hard.jsonl), 29 December | that shortcoming repaired | 138 | 138 | none |
| [Seed 4, 1 to 98](2026-12-30-seed-4-first-98.jsonl), night to 30 December. One has no result, as its machines did not all start | the same | 1,390 | 1,365 | **73: 4 of 15, 98: 21 of 22** |
| [Seed 6, 1 to 79](2026-12-30-seed-6-first-79.jsonl), 30 December. Four have no result | with paced wakes, the queue of a minute, and `keep` | 1,199 | 1,195 | 2: 1 of 24, 77: 3 of 14 |
| **[Seed 8, 1 to 40](2026-12-30-seed-8-final-40.jsonl)**, 30 December. 12 machines answered late, and were right | the version before the last two changes | 558 | 558 | none |
| **[Seed 9, 1 to 110](2026-12-31-seed-9-final-110.jsonl)**, night to 31 December. 63 answered late, and were right | **final version** | **1,561** | **1,556** | **50: 5 of 22** |

## The round that lost everything

24 machines of 256 MiB, on a server that sends 1 Gbit/s, each writing 64 MiB to its disk just before a notice of 60 s. That is up to 7.1 GB to send, of which 6.4 GB fit. The server is also nearly out of memory. We ran it again and again ([raw](lost-2-4/repeats.jsonl)):

| bozo | Guard | Survived of 24 |
|---|---|---|
| Before | on | 0, 0, 0 |
| Before | off | 22 with their memory, disks not known; 3, one of them with a disk that was wrong or not known |
| After | on | **24, 24** |
| After | off | 20 |

The first 0 is the round itself. The test counts the runs without a guard as 0 in the raw lines, because the checksum of the last write was missing or did not match. It could not tell those two apart then. Now it can.

**What was wrong**

- The guard went on taking points while the server ran out of memory, until nothing on it moved any more ([what the server did](lost-2-4/watch-of-the-repeat.txt)). It now takes none when less than 15% of the memory is left, and says so.
- bozo believed in 250 MiB/s where 120 were possible, began to save all machines at once, and hardly any was over in time. It now reads from the server's network devices how fast it sends, and where time is short it begins with four machines to find out.
- The guard began too late to know the speed. While that is only a guess it now takes its first point much earlier.

**What is still so.** This case is at the edge. With the guard off, 4 of 24 are lost. Later rounds have at most 14 machines on the slow network, so they do not test it again.

## Two lost by the repair

Round 3 of seed 3 was an easy one: 22 small machines, a fast network, 30 s. bozo needed all of its time, and 2 were still on the server ([its log](lost-3-3.txt)). Before the repair above, the same kind of round took 11 to 13 s.

The repair had bozo save four machines, take what they reached for the most the server can do, and hold the others back for that. But four machines are slow by themselves, whatever the server can do. Now it saves ever more at once, and stops adding only when that makes it no faster. Two tests keep both sides in place: a slow server that looked fast, and a fast one that looked slow.

With that, the easy round was run three times: 22 of 22 each, and the server was empty after 12.8, 14.2 and 13.9 s. The round that once lost everything was run twice: 24 of 24 each, after 33.6 and 51.1 s of its 60.

## Saved from one server, lost on the next

Round 73 of seed 4, in the night to 30 December: 14 small machines and one of 2.5 GiB that never rests. bozo emptied the server in 12 s of its 60. The test then counted only 11 of 15.

`w1` had taken 7 of the small ones and the large one, and ran out of memory 2 minutes and 46 seconds after the notice. Linux ended the large machine there, and Virtax's worker restarted ([its log](lost-4-73.txt)). So one machine was lost for certain. The other three did not answer the test in time. For two of them it said that their memory was wrong, but it said that of every machine that took longer than 60 s. We did not find a wrong checksum, and cannot rule one out for that round. The test now tells the two apart.

**This is not solved.** Virtax chooses where a machine goes, and bozo does not check whether that server can bear it.

## Twenty woken at once

Round 98 of seed 4: 22 machines, and no other server with room. bozo had all of them off the server after 11.5 s of 30, 20 of them asleep in the pool. That was right. Then the test made room, first on `w1` and some seconds later on `w2`. In between, bozo's agent saw room and woke all 20, and every one went to `w1`. It ran out of memory, and Linux ended one machine after the other.

Virtax lets a worker that puts memory away be given more than it has, so it did not refuse. bozo now wakes at most 4 at a time, and only while some worker has room both by what is in use and by what was given out, with 15% to spare. Until then a machine stays asleep, where it is safe.

With that, the same kind of round was run four times ([raw](2026-12-30-round-98-again.jsonl)): 22, 22, 22 and 21 of 22. The one that was missing had not answered within 10 s, right after 20 machines had woken. We looked at it some minutes later: it ran, had its token, had gone on counting, and its memory and its disk were right. So all 88 survived, and the raw line says 21. The test now asks for up to a minute, and writes down how many machines answered late (`answered_late`).

## The busy machine again, and why

Round 2 of seed 5 ([raw](2026-12-30-seed-5-first-3.jsonl)) was like round 73 of seed 4: bozo was done in 9 s, and 4.5 minutes after the notice Linux ended the busy machine of 2.5 GiB on its new server. Two of 15 did not count. For one of them the test was at fault, or would have been: it asked the busy machine for a checksum that it does not have.

**Why.** A machine that was hibernated keeps its saved memory beside every page it writes anew, so a busy one grows to twice its size. Virtax moves cold memory to the disk when machines hold more than `keep`, by default all but 2 GiB of the worker's memory. On our workers of 8 GiB, Virtax and the kernel need more than those 2 GiB themselves. So Linux ran out first. The lab now sets `keep = "4GiB"`.

This is a matter of small workers, and of their settings. bozo does not see it coming.

With `keep`, such a round was run four times ([raw](2026-12-30-busy-again.jsonl)): 15 of 15 each time, and no server ran out of memory.

## A control node that hangs

In round 77 of seed 6 three of 14 machines were still on the server at its end. In the middle of the 30 s the calls to Virtax's control node stopped being answered, for some 10 s ([bozo's log](lost-6-77.txt)).

It was our lab. An automatic update of Ubuntu had restarted the network of `ctl` at 06:10 UTC, and the second address was gone, at which the ingress node listens. That service then failed and began again every 5 to 9 s, 3,233 times, and now and then the network card of `ctl` stood still. The four rounds without a result are from that time too: in two of them the test itself lost its connection after the notice, and we do not know how they ended. The lab turns those updates off now.

bozo was not good at it either: it went on asking for a hibernation that was under way or over, and called that a failure. Now it goes by what the cluster says of the machine.

**On purpose.** We then stopped the control node for 9 s, 4 s after the notice, with 14 machines, 30 s, and full neighbours, three times (`2026-12-30-frozen-control.jsonl`): 14 of 14 each time, and the server was empty after 18.5, 18.7 and 19.4 s. A cluster with three control nodes would not stand still in that case. Ours has one.

In round 2 of the same seed one machine had its token and counted, and did not say within 60 s whether its memory was right. We do not know why.

## Two disks that were called wrong

In round 3 of seed 7 ([raw](2026-12-30-seed-7-first-3.jsonl)) the test said that the disks of two machines were wrong. A disk that is really wrong would be the worst that can happen here, so everything else waited for this.

The test had given each disk 20 s to be read and compared, had just begun to ask 8 machines at once, and did not tell a wrong checksum from none in time. Now it does, and keeps what the disk said. The same round was then run eight times ([raw](2026-12-30-disks-again.jsonl)), and on EC2 22 machines three times with the server killed the moment it was empty ([raw](../connections/2026-12-30-killed-when-empty.jsonl)): **all 178 disks were right.** So we think that the two were slow, and cannot prove it, as they were removed before we could look.

## Half a minute in which nothing moved

Round 50 of seed 9, in the night to 31 December: 5 of 22 machines were still on the server at its end. The notice was 60 s, and between 16 and 44 s after it no move and no hibernation ended ([bozo's log](lost-9-50/bozo.txt), [what was left](lost-9-50/left.txt)). Then 15 machines were saved within 7 s, and the time was up for the rest.

All four servers of the lab wrote almost nothing to their logs in that time, those that had no part in the rescue too, and transfers between them broke off. They are VMs on one shared machine, so we think that this machine stood still. We have no measurement that proves it. Ten seconds more would have been enough. A cloud's servers do not share a host like that, but bozo has no answer to a network or a pool that stops for half of the notice.
