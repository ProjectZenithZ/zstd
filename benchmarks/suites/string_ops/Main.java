import java.util.HashMap;

public class Main {
    public static void main(String[] args) {
        String[] labels = {
            "item_a", "item_bb", "item_ccc", "item_dddd",
            "node_a", "node_bb", "node_ccc", "node_dddd",
            "tile_a", "tile_bb", "tile_ccc", "tile_dddd"
        };

        long total = 0;
        for (int round = 0; round < 50; round++) {
            HashMap<Integer, String> table = new HashMap<>();
            for (int i = 0; i < 200; i++) {
                table.put(i, labels[(i + round) % 12]);
            }
            long hits = 0;
            for (int j = 0; j < 200; j++) {
                String val = table.getOrDefault(j, "miss");
                if (val.equals("item_a") || val.equals("node_bb") || val.equals("tile_ccc")) {
                    hits++;
                }
            }
            total += hits + table.size();
        }
        System.out.println(total);
    }
}
