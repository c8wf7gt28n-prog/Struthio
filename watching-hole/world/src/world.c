#include "wh_world.h"

_Static_assert(sizeof(wh_event) == 24, "Review the event record format");
_Static_assert(WH_HISTORY_CAP > 0 && WH_HISTORY_CAP < UINT32_MAX, "Invalid history size");
/* The state hash reads each room's first 20 bytes and both actors whole. Keep them free of padding. */
_Static_assert(offsetof(wh_room_state, object_bits) == 16 && offsetof(wh_room_state, tread) == 20 &&
               sizeof(wh_room_state) == 52, "Review the room record the hash reads");
_Static_assert(sizeof(wh_kasandra) == 10 && sizeof(wh_observer) == 8, "Review the actor records the hash reads");

static void bytes_zero(void *ptr, size_t count)
{
    uint8_t *p = ptr;
    while (count-- != 0u) *p++ = 0u;
}

static int valid_world(const wh_world *w)
{
    return w && w->magic == WH_MAGIC && w->version == WH_VERSION &&
           w->room_count <= WH_MAX_ROOMS && w->edge_count <= WH_MAX_EDGES &&
           w->next_sequence > 0 && w->minute <= INT32_MAX;
}

static int ready(const wh_world *w, const wh_history *h)
{
    return valid_world(w) && h && h->count <= WH_HISTORY_CAP &&
           (!h->count || h->event[h->count - 1u].sequence == w->next_sequence - 1u);
}

static int text_fits(const char *src, size_t cap)
{
    if (!src || !*src) return 0;
    while (cap--) if (!*src++) return 1;
    return 0;
}

static void text_copy(char *dst, const char *src)
{
    while ((*dst++ = *src++) != '\0') { }
}

static int same_text(const char *a, const char *b, size_t cap)
{
    while (cap-- && *a == *b) {
        if (!*a) return 1;
        ++a;
        ++b;
    }
    return 0;
}

void wh_init(wh_world *world, uint32_t seed)
{
    if (!world) return;
    bytes_zero(world, sizeof *world);
    world->magic = WH_MAGIC;
    world->version = WH_VERSION;
    world->seed = seed;
    world->next_sequence = 1u;
    world->kasandra.room = WH_ROOM_NONE;
    world->kasandra.active_version = 9u;
    world->kasandra.continuity = 128u;
    world->observer.reliability = 128u;
}

int wh_room_define(wh_world *world, uint16_t id, const char *code, const char *name,
                   uint8_t sector, uint8_t views, uint64_t systems)
{
    wh_room_def *def;
    if (!valid_world(world) || world->next_sequence != 1u || id >= WH_MAX_ROOMS ||
        world->room_count >= WH_MAX_ROOMS || views == 0u || views > WH_MAX_VIEWS) return -1;
    def = &world->room[id];
    if (def->active || !text_fits(code, sizeof def->code) || !text_fits(name, sizeof def->name)) return -2;
    for (uint16_t i = 0; i < WH_MAX_ROOMS; ++i) {
        if (world->room[i].active && same_text(code, world->room[i].code, sizeof def->code)) return -3;
    }
    ++world->room_count;
    text_copy(def->code, code);
    text_copy(def->name, name);
    def->id = id;
    def->sector = sector;
    def->view_count = views;
    def->systems = systems;
    def->active = 1u;
    world->state[id].memory = 1u;
    world->state[id].safety = 64u;
    return 0;
}

int wh_connect(wh_world *world, uint16_t from, uint16_t to, uint8_t kind,
               uint8_t system, uint8_t open)
{
    wh_edge *edge;
    if (!valid_world(world) || world->next_sequence != 1u || world->edge_count >= WH_MAX_EDGES) return -1;
    if (!wh_room(world, from) || !wh_room(world, to)) return -2;
    if (kind < WH_EDGE_DOOR || kind > WH_EDGE_MEMORY || system >= 64u || open > 1u) return -3;
    edge = &world->edge[world->edge_count++];
    edge->from = from;
    edge->to = to;
    edge->kind = kind;
    edge->system = system;
    edge->open = open;
    edge->reserved = 0u;
    return 0;
}

/* Field numbers are stable across builds. Keep the width and storage binding
 * together so replay, direct edits and system changes share one schema. */
typedef struct {
    void *address;
    enum { BYTE, SIGNED_SHORT, ROOM_ID, WORD } width;
    int32_t low;
    int32_t high;
} slot;

static int lookup(wh_world *w, uint16_t room, uint8_t field, slot *s)
{
    s->width = BYTE;
    s->low = 0;
    s->high = UINT8_MAX;
    if (field >= WH_F_TEMPERATURE && field <= WH_F_ANNUAL) {
        if (!wh_room(w, room)) return 0;
        wh_room_state *r = &w->state[room];
        switch (field) {
        case WH_F_TEMPERATURE:
        case WH_F_PRESSURE:
        case WH_F_WATER:
            s->address = field == WH_F_TEMPERATURE ? &r->temperature :
                         field == WH_F_PRESSURE ? &r->pressure : &r->water;
            s->width = SIGNED_SHORT;
            s->low = field == WH_F_WATER ? 0 : INT16_MIN;
            s->high = INT16_MAX;
            break;
        case WH_F_POWER: s->address = &r->power; break;
        case WH_F_DOOR: s->address = &r->door; break;
        case WH_F_DAMAGE: s->address = &r->damage; break;
        case WH_F_MEMORY: s->address = &r->memory; break;
        case WH_F_OBSERVATION: s->address = &r->observation; break;
        case WH_F_SAFETY: s->address = &r->safety; break;
        case WH_F_VIEW:
            s->address = &r->view;
            s->high = w->room[room].view_count - 1;
            break;
        case WH_F_EPOCH: s->address = &r->epoch; break;
        case WH_F_OBJECT_BITS:case WH_F_TREAD:case WH_F_VISITED:case WH_F_CAT_TIME:
        case WH_F_MADE:case WH_F_FURNITURE:case WH_F_SURVEY:case WH_F_PATINA:case WH_F_ANNUAL:
            s->address=field==WH_F_TREAD?&r->tread:field==WH_F_VISITED?&r->visited:
                       field==WH_F_CAT_TIME?&r->cat_time:field==WH_F_MADE?&r->made:
                       field==WH_F_FURNITURE?&r->furniture:field==WH_F_SURVEY?&r->survey:
                       field==WH_F_PATINA?&r->patina:field==WH_F_ANNUAL?&r->annual:&r->object_bits;
            s->width = WORD;
            s->high = INT32_MAX;
            break;
        default: return 0;
        }
        return 1;
    }
    if (room != WH_ROOM_NONE) return 0;
    switch (field) {
    case WH_F_WORLD_MINUTE:
        s->address = &w->minute;
        s->width = WORD;
        s->low = (int32_t)w->minute;
        s->high = INT32_MAX;
        break;
    case WH_F_KAS_ROOM:
        s->address = &w->kasandra.room;
        s->width = ROOM_ID;
        s->high = WH_ROOM_NONE;
        break;
    case WH_F_KAS_TRUST: s->address = &w->kasandra.trust; break;
    case WH_F_KAS_FEAR: s->address = &w->kasandra.fear; break;
    case WH_F_KAS_AUTONOMY: s->address = &w->kasandra.autonomy; break;
    case WH_F_KAS_CONTINUITY: s->address = &w->kasandra.continuity; break;
    case WH_F_KAS_PRIVACY: s->address = &w->kasandra.privacy; break;
    case WH_F_KAS_FATIGUE: s->address = &w->kasandra.fatigue; break;
    case WH_F_OBS_PATIENCE: s->address = &w->observer.patience; break;
    case WH_F_OBS_RELIABILITY: s->address = &w->observer.reliability; break;
    case WH_F_OBS_PROTECTIVE: s->address = &w->observer.protective; break;
    case WH_F_OBS_INTRUSION: s->address = &w->observer.intrusion; break;
    case WH_F_OBS_RITUAL: s->address = &w->observer.ritual; break;
    case WH_F_OBS_ABSENCE: s->address = &w->observer.absence; break;
    case WH_F_OBS_LAST_SIGNAL:
        s->address = &w->observer.last_signal;
        s->high = WH_SIGNAL_BREACH_PRIVACY;
        break;
    default: return 0;
    }
    return 1;
}

static int32_t read_slot(const slot *s)
{
    switch (s->width) {
    case BYTE: return *(const uint8_t *)s->address;
    case SIGNED_SHORT: return *(const int16_t *)s->address;
    case ROOM_ID: return *(const uint16_t *)s->address;
    case WORD: return (int32_t)*(const uint32_t *)s->address;
    }
    return 0;
}

static void write_slot(const slot *s, int32_t value)
{
    switch (s->width) {
    case BYTE: *(uint8_t *)s->address = (uint8_t)value; break;
    case SIGNED_SHORT: *(int16_t *)s->address = (int16_t)value; break;
    case ROOM_ID: *(uint16_t *)s->address = (uint16_t)value; break;
    case WORD: *(uint32_t *)s->address = (uint32_t)value; break;
    }
}

static int valid_value(const wh_world *w, const slot *s, int32_t value)
{
    return value >= s->low && value <= s->high &&
           (s->width != ROOM_ID || value == WH_ROOM_NONE || wh_room(w, (uint16_t)value));
}

static int valid_metadata(uint8_t field, uint8_t actor, uint8_t type)
{
    if (actor < WH_ACTOR_WORLD || actor > WH_ACTOR_HISTORY) return 0;
    switch (type) {
    case WH_EVENT_SET: return 1;
    case WH_EVENT_CLOCK: return field == WH_F_WORLD_MINUTE;
    case WH_EVENT_MOVE: return field == WH_F_KAS_ROOM;
    case WH_EVENT_SIGNAL: return field >= WH_F_KAS_TRUST && field <= WH_F_OBS_LAST_SIGNAL;
    case WH_EVENT_SYSTEM: return field >= WH_F_TEMPERATURE && field <= WH_F_OBJECT_BITS;
    default: return 0;
    }
}

/* CRC-16/CCITT over fixed-width little-endian values. This detects accidental
 * corruption. It does not authenticate a save. */
static uint16_t crc_word(uint16_t crc, uint32_t word, unsigned bytes)
{
    while (bytes--) {
        crc ^= (uint16_t)((word & 255u) << 8);
        word >>= 8;
        for (unsigned i = 0; i < 8; ++i)
            crc = (uint16_t)((crc << 1) ^ ((crc & 0x8000u) ? 0x1021u : 0u));
    }
    return crc;
}

static uint16_t checksum(const wh_event *e)
{
    uint16_t crc = crc_word(UINT16_MAX, e->sequence, 4);
    crc = crc_word(crc, e->minute, 4);
    crc = crc_word(crc, e->room, 2);
    crc = crc_word(crc, e->type, 1);
    crc = crc_word(crc, e->field, 1);
    crc = crc_word(crc, (uint32_t)e->before, 4);
    crc = crc_word(crc, (uint32_t)e->after, 4);
    crc = crc_word(crc, e->actor, 1);
    return crc_word(crc, e->reserved, 1);
}

int wh_set(wh_world *w, wh_history *h, uint16_t room, uint8_t field,
           int32_t value, uint8_t actor, uint8_t type)
{
    slot s;
    if (!ready(w, h) || !valid_metadata(field, actor, type)) return -1;
    if (!lookup(w, room, field, &s) || !valid_value(w, &s, value)) return -2;
    int32_t before = read_slot(&s);
    if (before == value) return 0;
    if (h->count >= WH_HISTORY_CAP || w->next_sequence == UINT32_MAX) {
        if (h->rejected < UINT32_MAX) ++h->rejected;
        return -3;
    }

    wh_event *e = &h->event[h->count];
    e->sequence = w->next_sequence;
    e->minute = field == WH_F_WORLD_MINUTE ? (uint32_t)value : w->minute;
    e->room = room;
    e->type = type;
    e->field = field;
    e->before = before;
    e->after = value;
    e->actor = actor;
    e->reserved = 0;
    e->crc16 = checksum(e);
    write_slot(&s, value);
    ++h->count;
    ++w->next_sequence;
    return 1;
}

/* Reverse a validated prefix in place. Nothing beyond h->count is committed.
 * This keeps rollback independent of the size of the replay or world. */
static void undo(wh_world *w, const wh_history *h, uint32_t start, uint32_t end)
{
    while (end > start) {
        const wh_event *e = &h->event[--end];
        slot s;
        if (lookup(w, e->room, e->field, &s)) write_slot(&s, e->before);
        --w->next_sequence;
    }
}

static int cancel(wh_world *w, wh_history *h, uint32_t start)
{
    undo(w, h, start, h->count);
    h->count = start;
    return -1;
}

/* Only for the live game's uncommitted events, never for untrusted data. */
int wh_cancel_turn(wh_world *w, wh_history *h, uint32_t start)
{
    if(!ready(w,h) || start>h->count) return 0;
    cancel(w,h,start);
    return 1;
}

static int adjust(wh_world *w, wh_history *h, uint16_t room, uint8_t field,
                  int32_t delta, uint8_t actor, uint8_t type)
{
    slot s;
    if (!lookup(w, room, field, &s)) return -1;
    int64_t value = (int64_t)read_slot(&s) + delta;
    if (value < s.low) value = s.low;
    if (value > s.high) value = s.high;
    return wh_set(w, h, room, field, (int32_t)value, actor, type);
}

int wh_system_delta(wh_world *w, wh_history *h, uint8_t system,
                    uint8_t field, int32_t delta, uint8_t actor)
{
    int changed = 0;
    if (!ready(w, h) || system >= 64u || !valid_metadata(field, actor, WH_EVENT_SYSTEM) ||
        field > WH_F_SAFETY) return -1;
    uint32_t start = h->count;
    uint64_t mask = UINT64_C(1) << system;
    for (uint16_t id = 0; id < WH_MAX_ROOMS; ++id) {
        if (!w->room[id].active || !(w->room[id].systems & mask)) continue;
        int result = adjust(w, h, id, field, delta, actor, WH_EVENT_SYSTEM);
        if (result < 0) return cancel(w, h, start);
        changed += result;
    }
    return changed;
}

int wh_signal(wh_world *w, wh_history *h, uint8_t signal, uint8_t strength)
{
    int amount = strength == 0u ? 1 : strength;
    if (!ready(w, h) || signal < WH_SIGNAL_TAP || signal > WH_SIGNAL_BREACH_PRIVACY) return -1;
    uint32_t start = h->count;
    if (wh_set(w, h, WH_ROOM_NONE, WH_F_OBS_LAST_SIGNAL, signal,
               WH_ACTOR_OBSERVER, WH_EVENT_SIGNAL) < 0) return -1;

    struct effect { uint8_t field; int delta; } effects[4];
    unsigned count = 0;
    switch (signal) {
    case WH_SIGNAL_TAP:
        effects[count++] = (struct effect){ WH_F_OBS_RITUAL, amount };
        effects[count++] = (struct effect){ WH_F_KAS_TRUST, amount / 2 + 1 };
        break;
    case WH_SIGNAL_LOOK:
        effects[count++] = (struct effect){ WH_F_OBS_INTRUSION, amount };
        effects[count++] = (struct effect){ WH_F_KAS_FEAR, amount / 2 + 1 };
        break;
    case WH_SIGNAL_RETURNED:
        effects[count++] = (struct effect){ WH_F_OBS_RELIABILITY, amount };
        effects[count++] = (struct effect){ WH_F_OBS_ABSENCE, -amount };
        break;
    case WH_SIGNAL_RESPECT_PRIVACY:
        effects[count++] = (struct effect){ WH_F_OBS_PATIENCE, amount };
        effects[count++] = (struct effect){ WH_F_OBS_PROTECTIVE, amount };
        effects[count++] = (struct effect){ WH_F_KAS_TRUST, amount };
        effects[count++] = (struct effect){ WH_F_KAS_PRIVACY, amount };
        break;
    case WH_SIGNAL_BREACH_PRIVACY:
        effects[count++] = (struct effect){ WH_F_OBS_INTRUSION, amount * 2 };
        effects[count++] = (struct effect){ WH_F_KAS_TRUST, -amount * 2 };
        effects[count++] = (struct effect){ WH_F_KAS_FEAR, amount };
        break;
    }
    for (unsigned i = 0; i < count; ++i) {
        if (adjust(w, h, WH_ROOM_NONE, effects[i].field, effects[i].delta,
                   WH_ACTOR_OBSERVER, WH_EVENT_SIGNAL) < 0) return cancel(w, h, start);
    }
    return 0;
}

static int hazardous(const wh_room_state *s)
{
    return s->water > 120 || s->safety < 30u;
}

static uint16_t safer_neighbor(const wh_world *w, uint16_t room)
{
    uint16_t best = room;
    int best_score = INT16_MIN;
    for (uint16_t i = 0; i < w->edge_count; ++i) {
        const wh_edge *e = &w->edge[i];
        if (!e->open || e->from != room || !wh_room(w, e->to)) continue;
        if (e->kind != WH_EDGE_DOOR && e->kind != WH_EDGE_CRAWL &&
            e->kind != WH_EDGE_LADDER && e->kind != WH_EDGE_LIFT) continue;
        const wh_room_state *s = &w->state[e->to];
        if (hazardous(s)) continue;
        int score = s->safety - s->water / 2 - s->damage / 3;
        if (score > best_score || (score == best_score && e->to < best)) {
            best_score = score;
            best = e->to;
        }
    }
    return best;
}

int wh_tick(wh_world *w, wh_history *h, uint32_t minutes)
{
    if (!ready(w, h) || !minutes || minutes > INT32_MAX - w->minute) return -1;
    uint16_t room = w->kasandra.room;
    if (room != WH_ROOM_NONE && !wh_room(w, room)) return -1;
    uint32_t start = h->count;
    uint32_t end = w->minute + minutes;
    int32_t fatigue = (int32_t)(end / 15u - w->minute / 15u);
    if (wh_set(w, h, WH_ROOM_NONE, WH_F_WORLD_MINUTE, (int32_t)end,
               WH_ACTOR_WORLD, WH_EVENT_CLOCK) < 0) return -1;
    if (adjust(w, h, WH_ROOM_NONE, WH_F_KAS_FATIGUE, fatigue,
               WH_ACTOR_KASANDRA, WH_EVENT_SET) < 0) return cancel(w, h, start);
    if (room != WH_ROOM_NONE) {
        if (adjust(w, h, room, WH_F_MEMORY, 1,
                   WH_ACTOR_KASANDRA, WH_EVENT_SET) < 0) return cancel(w, h, start);
        if (hazardous(&w->state[room])) {
            uint16_t next = safer_neighbor(w, room);
            if (wh_set(w, h, WH_ROOM_NONE, WH_F_KAS_ROOM, next, WH_ACTOR_KASANDRA,
                       WH_EVENT_MOVE) < 0) return cancel(w, h, start);
        }
    }
    return 0;
}

int wh_apply(wh_world *w, const wh_event *e)
{
    slot s;
    if (!valid_world(w) || !e || e->reserved || e->sequence != w->next_sequence ||
        e->sequence == UINT32_MAX || e->crc16 != checksum(e)) return -1;
    if (!valid_metadata(e->field, e->actor, e->type) || !lookup(w, e->room, e->field, &s) ||
        e->before != read_slot(&s) || e->before == e->after || !valid_value(w, &s, e->after)) return -2;
    if (e->minute != (e->field == WH_F_WORLD_MINUTE ? (uint32_t)e->after : w->minute)) return -3;
    write_slot(&s, e->after);
    ++w->next_sequence;
    return 0;
}

void wh_clone_layout(wh_world *target, const wh_world *source)
{
    if (!target || target == source || !valid_world(source)) return;
    wh_init(target, source->seed);
    for (uint16_t i = 0; i < WH_MAX_ROOMS; ++i) {
        const wh_room_def *d = &source->room[i];
        if (d->active)
            (void)wh_room_define(target, i, d->code, d->name, d->sector, d->view_count, d->systems);
    }
    for (uint16_t i = 0; i < source->edge_count; ++i) {
        const wh_edge *e = &source->edge[i];
        (void)wh_connect(target, e->from, e->to, e->kind, e->system, e->open);
    }
}

int wh_replay(wh_world *target, const wh_history *history)
{
    if (!valid_world(target) || !history || history->count > WH_HISTORY_CAP) return -1;
    for (uint32_t i = 0; i < history->count; ++i) {
        if (wh_apply(target, &history->event[i]) != 0) {
            undo(target, history, 0, i);
            return -2;
        }
    }
    return 0;
}

static uint32_t hash_bytes(uint32_t hash, const void *data, size_t count)
{
    const uint8_t *p = (const uint8_t *)data;
    while (count-- != 0u) { hash ^= *p++; hash *= UINT32_C(16777619); }
    return hash;
}

static uint32_t state_hash(const wh_world *world, size_t rooms)
{
    uint32_t hash = UINT32_C(2166136261);
    if (!valid_world(world)) return 0;
    hash = hash_bytes(hash, &world->version, sizeof world->version);
    hash = hash_bytes(hash, &world->seed, sizeof world->seed);
    hash = hash_bytes(hash, &world->next_sequence, sizeof world->next_sequence);
    hash = hash_bytes(hash, &world->minute, sizeof world->minute);
    /* Preserve the old 20-byte record stream until the first occupied
       address. The new lane follows the old one, in the same room order. */
    const size_t prefix=offsetof(wh_room_state,tread);
    int occupied=0,surveyed=0,annual=0;
    for(size_t i=0;i<rooms;i++){
        const wh_room_state *r=world->state+i;
        hash=hash_bytes(hash,r,prefix);
        if(r->annual)annual=1;
        if(r->survey||r->patina)surveyed=1;
        if(r->tread||r->visited||r->cat_time||r->made||r->furniture)occupied=1;
    }
    if(occupied)for(size_t i=0;i<rooms;i++)
        hash=hash_bytes(hash,&world->state[i].tread,offsetof(wh_room_state,survey)-prefix);
    if(surveyed)for(size_t i=0;i<rooms;i++)
        hash=hash_bytes(hash,&world->state[i].survey,sizeof(uint32_t)*2);
    if(annual)for(size_t i=0;i<rooms;i++)
        hash=hash_bytes(hash,&world->state[i].annual,sizeof(uint32_t));
    hash = hash_bytes(hash, &world->kasandra, sizeof world->kasandra);
    hash = hash_bytes(hash, &world->observer, sizeof world->observer);
    return hash;
}

uint32_t wh_state_hash(const wh_world *world){return state_hash(world,WH_MAX_ROOMS);}
uint32_t wh_legacy_hash(const wh_world *world){return state_hash(world,512u);}

const wh_room_def *wh_room(const wh_world *world, uint16_t id)
{
    return valid_world(world) && id < WH_MAX_ROOMS && world->room[id].active ? &world->room[id] : NULL;
}

const wh_room_state *wh_room_state_get(const wh_world *world, uint16_t id)
{
    return wh_room(world, id) != NULL ? &world->state[id] : NULL;
}

