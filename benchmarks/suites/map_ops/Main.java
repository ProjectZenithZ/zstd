import java.util.HashMap;

public class Main {
    public static void main(String[] args) {
        HashMap<Long, Long> m = new HashMap<>();

        for (long i = 0; i < 2000; i++) {
            m.put(i, i * 3 + 1);
        }

        long lookupSum = 0;
        for (long j = 0; j < 10000; j++) {
            long key = (j * 13) % 2500;
            lookupSum += m.getOrDefault(key, 0L);
        }

        for (long k = 0; k < 2000; k++) {
            m.put(k, k * 5 + 2);
        }

        for (long r = 0; r < 500; r++) {
            m.remove(r * 4);
        }

        long remSum = 0;
        for (long v : m.values()) {
            remSum += v;
        }
        System.out.println(lookupSum + remSum);
    }
}
