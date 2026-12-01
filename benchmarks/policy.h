#include <stdint.h>

/* IDs 0 and 1 select the team defaults; IDs 2..7 select a saved primary. */
uint32_t primary(uint32_t team, uint32_t preference);
/* Zero means there is no new countdown to send. */
uint32_t countdown(uint32_t remaining_ms, uint32_t previous);
/* Each byte is 0 (ineligible), 1 (eligible) or 2 (eligible and voted). */
uint32_t vote(const uint8_t *roster, uint32_t count);
