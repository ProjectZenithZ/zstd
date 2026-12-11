#include <stdio.h>
#include <stdint.h>

static inline int64_t abs_int(int64_t x) { return x < 0 ? -x : x; }
static inline int64_t min_int(int64_t a, int64_t b) { return a < b ? a : b; }
static inline int64_t max_int(int64_t a, int64_t b) { return a > b ? a : b; }
static inline int64_t clamp_int(int64_t x, int64_t lo, int64_t hi) {
    if (x < lo) return lo;
    if (x > hi) return hi;
    return x;
}

int main(void) {
    int64_t acc = 0;
    for (int64_t i = 0; i < 100000; i++) {
        int64_t v = (i * 17) % 1000 - 500;
        int64_t a = abs_int(v);
        int64_t c = clamp_int(a, 50, 400);
        int64_t m = min_int(c, max_int(100, i % 500));
        acc += m;
    }
    printf("%lld\n", (long long)acc);
    return 0;
}
