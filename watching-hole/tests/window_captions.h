/* Kas's line at each window plate (commands 696-699). The pairing follows
 * words/deep_views.tsv: 289-292 full bath, 293-296 empty bath, 301-304
 * reading, 305-308 flood and 309-312 four cups at the Warm Wall. Plates
 * 297-300 are story pictures with no window of their own. */
#ifndef WINDOW_CAPTIONS_H
#define WINDOW_CAPTIONS_H
#include <stddef.h>

static const struct { int plate; const char *line; } window_captions[] = {
    {289, "It was a swimming bath. All this time I've been drinking the water."},
    {290, "Somebody has wrapped a towel round the end of the board to stop it knocking."},
    {291, "The cubicle doors are numbered on the inside too."},
    {292, "Someone's undone the laces all the way down to the toes."},
    {293, "The rail throws a straight shadow all the way to the bottom."},
    {294, "Three people lay here. Somebody went round each of them with a bit of chalk."},
    {295, "A round window at the deep end. I can see my own hand on the other side."},
    {296, "Three wet prints. Both shoes are still here."},
    {301, "I was halfway down a page when I felt you pick me up."},
    {302, "I can see the print of my forehead on the glass from here."},
    {303, "The door catches on that board. I leave it like that so I'll hear it open."},
    {304, "That's where all the needles went."},
    {305, "The wool's gone heavy. Give me a hand with this end."},
    {306, "You could see the water coming before I could."},
    {307, "I've stood on the same dry board for twenty minutes."},
    {308, "I can feel the current coming through the floor."},
    {309, "We saved the chipped cup for you."},
    {310, "Eight caught me looking up. She looked up too."},
    {311, "From the door you can see how little it took to make two beds."},
    {312, "There's a fourth shadow under the table. I counted twice."},
};

static const char *window_caption(int plate)
{
    for (size_t i = 0; i < sizeof window_captions / sizeof *window_captions; ++i)
        if (window_captions[i].plate == plate) return window_captions[i].line;
    return NULL;
}
#endif
