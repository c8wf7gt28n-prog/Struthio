#ifndef WH_FOLIO_H
#define WH_FOLIO_H
#include <stdint.h>
/* Unscaled artwork is a packed one-bit 800 x 480 full bleed panel.
 * Coordinates are measured in the unmirrored original. */
void folio(uint8_t *dest,int id,int left,int top,int width,int mirror);
#endif
