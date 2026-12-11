#include <stdio.h>
#include <stdint.h>
#include <stdlib.h>

#define CAP 4096
#define MASK (CAP - 1)

typedef struct {
    int64_t key;
    int64_t value;
    uint8_t state; /* 0 = empty, 1 = occupied, 2 = tombstone */
} Entry;

static uint64_t hash_i64(int64_t k) {
    uint64_t x = (uint64_t)k;
    x = (x ^ (x >> 30)) * 0xbf58476d1ce4e5b9ULL;
    x = (x ^ (x >> 27)) * 0x94d049bb133111ebULL;
    return x ^ (x >> 31);
}

static void ht_set(Entry *t, int64_t key, int64_t value) {
    uint64_t idx = hash_i64(key) & MASK;
    int64_t first_tomb = -1;
    for (;;) {
        if (t[idx].state == 0) {
            uint64_t dst = first_tomb >= 0 ? (uint64_t)first_tomb : idx;
            t[dst].key = key;
            t[dst].value = value;
            t[dst].state = 1;
            return;
        }
        if (t[idx].state == 1 && t[idx].key == key) {
            t[idx].value = value;
            return;
        }
        if (t[idx].state == 2 && first_tomb < 0) {
            first_tomb = (int64_t)idx;
        }
        idx = (idx + 1) & MASK;
    }
}

static int64_t ht_get_or(const Entry *t, int64_t key, int64_t fallback) {
    uint64_t idx = hash_i64(key) & MASK;
    for (;;) {
        if (t[idx].state == 0) return fallback;
        if (t[idx].state == 1 && t[idx].key == key) return t[idx].value;
        idx = (idx + 1) & MASK;
    }
}

static void ht_remove(Entry *t, int64_t key) {
    uint64_t idx = hash_i64(key) & MASK;
    for (;;) {
        if (t[idx].state == 0) return;
        if (t[idx].state == 1 && t[idx].key == key) {
            t[idx].state = 2;
            return;
        }
        idx = (idx + 1) & MASK;
    }
}

int main(void) {
    Entry *t = (Entry *)calloc(CAP, sizeof(Entry));

    for (int64_t i = 0; i < 2000; i++) {
        ht_set(t, i, i * 3 + 1);
    }

    int64_t lookup_sum = 0;
    for (int64_t j = 0; j < 10000; j++) {
        int64_t key = (j * 13) % 2500;
        lookup_sum += ht_get_or(t, key, 0);
    }

    for (int64_t k = 0; k < 2000; k++) {
        ht_set(t, k, k * 5 + 2);
    }

    for (int64_t r = 0; r < 500; r++) {
        ht_remove(t, r * 4);
    }

    int64_t rem_sum = 0;
    for (int i = 0; i < CAP; i++) {
        if (t[i].state == 1) {
            rem_sum += t[i].value;
        }
    }

    free(t);
    printf("%lld\n", (long long)(lookup_sum + rem_sum));
    return 0;
}
