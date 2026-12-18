/*
 * render.h — what the renderer offers beyond kas_scene_render (scene.h).
 *
 * The renderer still decides nothing: these only say how the placeholder art is
 * laid out, so the core can send coordinates that agree with it.
 */
#ifndef KAS_RENDER_H
#define KAS_RENDER_H

#include <stdint.h>
#include "scene.h"

/* Where her feet go for this place, view and pose. kas_scene_render uses the
 * same spot whenever a scene has her_y <= 0, so a core that does not care
 * about screen coordinates can leave her_x and her_y at 0. It also uses it,
 * whatever her_x and her_y say, for the poses tied to the room's furniture
 * (POSE_SIT and POSE_LIE on the seat or bed, POSE_CROUCH and POSE_PAUSE at the
 * room's work), since only the renderer knows where those are drawn. */
void kas_scene_spot(uint8_t place, uint8_t view, uint8_t pose, int16_t *x, int16_t *y);

/* The stamp stencilled in each place when a scene gives none:
 * "B2-01" (the Wake Room) .. "B2-16" (the Duct Mouth), in enum kas_place order. */
const char *kas_scene_stamp(uint8_t place);

#endif /* KAS_RENDER_H */
