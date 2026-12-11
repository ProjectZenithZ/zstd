def abs_int(x: int) -> int:
    return -x if x < 0 else x


def min_int(a: int, b: int) -> int:
    return a if a < b else b


def max_int(a: int, b: int) -> int:
    return a if a > b else b


def clamp_int(x: int, lo: int, hi: int) -> int:
    if x < lo:
        return lo
    if x > hi:
        return hi
    return x


acc = 0
for i in range(100000):
    v = (i * 17) % 1000 - 500
    a = abs_int(v)
    c = clamp_int(a, 50, 400)
    m = min_int(c, max_int(100, i % 500))
    acc += m

print(acc)
