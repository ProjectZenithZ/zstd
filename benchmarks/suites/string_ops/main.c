#include <stdio.h>
#include <stdint.h>
#include <string.h>

int main(void) {
    const char *labels[12] = {
        "item_a", "item_bb", "item_ccc", "item_dddd",
        "node_a", "node_bb", "node_ccc", "node_dddd",
        "tile_a", "tile_bb", "tile_ccc", "tile_dddd"
    };

    int64_t total = 0;
    for (int round = 0; round < 50; round++) {
        const char *table[200];
        for (int i = 0; i < 200; i++) {
            table[i] = labels[(i + round) % 12];
        }
        int64_t hits = 0;
        for (int j = 0; j < 200; j++) {
            const char *val = table[j];
            if (strcmp(val, "item_a") == 0 || strcmp(val, "node_bb") == 0 || strcmp(val, "tile_ccc") == 0) {
                hits++;
            }
        }
        total += hits + 200;
    }
    printf("%lld\n", (long long)total);
    return 0;
}
