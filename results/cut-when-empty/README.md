# Killed the moment it is empty

`CUT=empty DISK_MIB=64 NET=1gbit lab/gate bozo 60 12`: every machine writes 64 MiB to its disk just before the notice, the server sends at most 1 Gbit/s, and it is killed within about 0.1 s of bozo calling it empty.

12 of 12 machines survived, twice, with every disk right. The server was empty after 31.4 and 31.9 s.

This does not prove that an empty server never holds a write that is not in the pool: the rescue may simply have been slow enough. bozo now asks virtax itself, by draining the empty worker, and says `clear` once virtax says that it holds nothing. 29 December 2026, virtax 0.1.26, the nested lab.
