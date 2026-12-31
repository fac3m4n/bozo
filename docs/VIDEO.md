# The video: under 3 minutes

A screen recording with a voice. Judges score the technology, so nearly all of it shows bozo running.

## What to say, and what is on the screen

**1. `./replay`, from its start (35 s)**

> Spot servers cost up to ninety percent less. But the cloud can take them back at any moment, and everything in memory is gone.
>
> These are two recorded runs on real servers. Twenty-two virtual machines, thirty seconds of notice. On the left is virtax's own drain. It is made for maintenance, so it is slow and careful. On the right is bozo.
>
> Drain saved twelve. Bozo saved all twenty-two.

**2. Google, live: `lab/show` (55 s)**

> Now live, on Google Cloud. This is a real spot server with twenty-two machines, and each one has an open connection. I ask Google to take the server back. The notice is real, and so is the end.
>
> Bozo hears the notice by itself and starts moving machines, while they keep running. After about ten seconds, the server is empty.
>
> I speed up the wait here. Now Google cuts the server off. All twenty-two machines are still running, and every connection is still open.

**3. `src/rescue.rs`, the head of the file and the loop (40 s)**

> The hard part is that a live move cannot be taken back. If the server dies during a move, that machine is lost. So bozo starts a move only if there is still time to save everything another way.
>
> That other way is hibernation. The memory goes into virtax's shared pool, and another server wakes the machine later. This works even when every other server is full.

**4. The README: "A server with too much memory for its notice" (25 s)**

> And if a server holds too much for its notice, bozo saves some of it early. It asks virtax's kernel module what is not saved yet. In this test, drain saved none of five machines, and bozo saved all five.

**5. The README: "What it does not do" (15 s)**

> We killed servers hundreds of times. Some rounds lost machines, and those are written down too. Bozo runs on the released virtax, without a patch. Thank you.

## Before recording

- One terminal, dark, letters of size 18 or more. The browser with the README in a second window.
- Turn notifications off. No key, account number or billing page may be on the screen.
- Read the text aloud twice. It is meant to be spoken slowly.
- Each part can be recorded by itself and joined afterwards.

## Commands

```sh
./replay                                                        # part 1

# Part 2. The servers and the machines are made first, which takes some 15 minutes and is not filmed.
lab/gcp up
lab/gcp round                                                   # 22 machines; ends when all is ready
lab/gcp ssh 'eval "$(bin/cluster env)"; bin/show'               # film this window
lab/gcp interrupt w0                                            # in another window: Google takes the server
lab/gcp result                                                  # film this too: machines and connections, counted
```

**Never cut between the notice and the empty server.** The wait of nearly two minutes after that may be sped up, with a word on the screen that says so.

## Before handing in

- Every number said is in the README, and its raw line in `results/`.
- It is shorter than 3:00, and plays without signing in.
