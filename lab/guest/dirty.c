// A program that keeps writing to memory at a given rate, and says how it fares: one line a second.
//   dirty REGION_MIB HOT_MIB RATE_MIB_S
// It fills REGION with random bytes, then writes pages at random places of its first HOT MiB.
// Every page's number is kept a second time, and 2,000 pages a second are compared: `bad` must stay 0.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

static uint64_t seed = 88172645463325252ull;
static uint64_t next(void) { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; return seed; }
static uint64_t now(void) { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return t.tv_sec * 1000000000ull + t.tv_nsec; }
static int order(const void *a, const void *b) { uint32_t x = *(const uint32_t *)a, y = *(const uint32_t *)b; return (x > y) - (x < y); }

int main(int count, char **said) {
    if (count != 4) return 2;
    size_t pages = strtoul(said[1], 0, 10) * 256, hot = strtoul(said[2], 0, 10) * 256, rate = strtoul(said[3], 0, 10) * 256;
    char *region = aligned_alloc(4096, pages * 4096);
    uint64_t *kept = calloc(pages, sizeof *kept);
    uint32_t *took = malloc(sizeof *took * (rate + 1024));
    if (!region || !kept || !took) return 1;
    for (size_t at = 0; at < pages; at++) {
        uint64_t *page = (uint64_t *)(region + at * 4096);
        for (int word = 0; word < 512; word++) page[word] = next();
        kept[at] = page[0];
    }
    setvbuf(stdout, 0, _IOLBF, 0);
    puts("filled");
    uint64_t number = 0, second = now();
    for (;;) {
        size_t wrote = 0;
        uint64_t begun = now(), longest = 0;
        // A hundred bursts a second. A burst that comes late is not made up for: the rate falls instead.
        for (int burst = 0; burst < 100; burst++) {
            uint64_t due = begun + burst * 10000000ull, here = now();
            if (here < due) { struct timespec rest = {0, due - here}; nanosleep(&rest, 0); }
            if (now() > begun + 1000000000ull) break;
            for (size_t n = 0; n < rate / 100; n++) {
                size_t at = next() % hot;
                uint64_t from = now();
                *(volatile uint64_t *)(region + at * 4096) = kept[at] = ++number;
                uint64_t spent = now() - from;
                if (spent > longest) longest = spent;
                took[wrote++] = spent > UINT32_MAX ? UINT32_MAX : spent;
            }
        }
        int bad = 0;
        for (int n = 0; n < 2000; n++) { size_t at = next() % pages; bad += *(uint64_t *)(region + at * 4096) != kept[at]; }
        qsort(took, wrote, sizeof *took, order);
        printf("%llu mib=%zu p50_us=%.1f p99_us=%.1f max_ms=%.1f bad=%d\n", (unsigned long long)((now() - second) / 1000000000ull),
               wrote / 256, wrote ? took[wrote / 2] / 1e3 : 0, wrote ? took[wrote * 99 / 100] / 1e3 : 0, longest / 1e6, bad);
        uint64_t end = begun + 1000000000ull, here = now();
        if (here < end) { struct timespec rest = {0, end - here}; nanosleep(&rest, 0); }
    }
}
