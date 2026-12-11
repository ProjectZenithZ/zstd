m = {}

for i in range(2000):
    m[i] = i * 3 + 1

lookup_sum = 0
for j in range(10000):
    key = (j * 13) % 2500
    lookup_sum += m.get(key, 0)

for k in range(2000):
    m[k] = k * 5 + 2

for r in range(500):
    m.pop(r * 4, None)

rem_sum = sum(m.values())
print(lookup_sum + rem_sum)
