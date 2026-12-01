#include "policy.h"
#include <inttypes.h>
#include <stdio.h>
#include <time.h>

enum { calls = 1000000, rounds = 7 };

static double clock_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return ts.tv_sec * 1e9 + ts.tv_nsec;
}

int main(void) {
    const char *names[] = {"loadout", "countdown", "vote5", "vote32"};
    for (unsigned mode = 0; mode < 4; ++mode) {
        uint8_t roster[32];
        for (unsigned i = 0; i < 32; ++i) roster[i] = i % 3;
        for (int run = -1; run < rounds; ++run) {
            uint32_t previous = 0, sum = 0, n = mode == 2 ? 5 : 32;
            double begin = clock_ns();
            for (uint32_t i = 0; i < calls; ++i) {
                if (mode == 0) sum += primary(i % 2, i % 9);
                else if (mode == 1) {
                    uint32_t next = countdown(40000 - i % 40000, previous);
                    if (next) previous = next;
                    sum += next;
                } else {
                    roster[i % n] = (i / n + i % n) % 4 == 0 ? 0 : 1 + (i / n) % 2;
                    sum += vote(roster, n);
                }
            }
            double ns = (clock_ns() - begin) / calls;
            if (run >= 0) printf("%s %d %.3f %" PRIu32 "\n", names[mode], run, ns, sum);
        }
    }
}
