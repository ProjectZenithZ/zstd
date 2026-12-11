public class Main {
    static long absInt(long x) { return x < 0 ? -x : x; }
    static long minInt(long a, long b) { return a < b ? a : b; }
    static long maxInt(long a, long b) { return a > b ? a : b; }
    static long clampInt(long x, long lo, long hi) {
        if (x < lo) return lo;
        if (x > hi) return hi;
        return x;
    }

    public static void main(String[] args) {
        long acc = 0;
        for (long i = 0; i < 100000; i++) {
            long v = (i * 17) % 1000 - 500;
            long a = absInt(v);
            long c = clampInt(a, 50, 400);
            long m = minInt(c, maxInt(100, i % 500));
            acc += m;
        }
        System.out.println(acc);
    }
}
