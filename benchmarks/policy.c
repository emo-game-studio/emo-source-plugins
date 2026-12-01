#include "policy.h"

uint32_t primary(uint32_t team, uint32_t preference) {
    return preference >= 2 && preference <= 7 ? preference : team;
}

uint32_t countdown(uint32_t remaining_ms, uint32_t previous) {
    uint32_t next = remaining_ms / 1000 + (remaining_ms % 1000 != 0);
    return next == previous ? 0 : next;
}

uint32_t vote(const uint8_t *roster, uint32_t count) {
    uint32_t eligible = 0, votes = 0;
    for (uint32_t i = 0; i < count; ++i) {
        eligible += roster[i] != 0;
        votes += roster[i] == 2;
    }
    return eligible != 0 && 5 * votes >= 3 * eligible;
}
