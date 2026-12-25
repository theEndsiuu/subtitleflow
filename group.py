import json, math, re, sys; MAX_WORDS = int(sys.argv[1]) if len(sys.argv) > 1 else 4

words = json.load(open("tinyasr_latn.json", encoding="utf-8"))["words"]

# Gap oxiri yoki 0.6 soniyadan uzun pauzada ajratamiz
phrases, cur = [], []
for w in words:
    if cur and w["start"] - cur[-1]["end"] > 0.6:
        phrases.append(cur)
        cur = []
    cur.append(w)
    if re.search(r"[.?!…]$", w["text"]):
        phrases.append(cur)
        cur = []
if cur:
    phrases.append(cur)

# Har bir iborani 4 tadan oshmaydigan teng bo'laklarga bo'lamiz
groups = []
for p in phrases:
    k = math.ceil(len(p) / MAX_WORDS)
    for i in range(k):
        groups.append(p[len(p) * i // k : len(p) * (i + 1) // k])

def stamp(t):
    ms = round(t * 1000)
    h, ms = divmod(ms, 3600000)
    m, ms = divmod(ms, 60000)
    s, ms = divmod(ms, 1000)
    return f"{h:02}:{m:02}:{s:02},{ms:03}"

with open("tinyasr_grouped.srt", "w", encoding="utf-8") as f:
    for i, g in enumerate(groups):
        start, end = g[0]["start"], g[-1]["end"] + 0.3
        if i + 1 < len(groups):
            nxt = groups[i + 1][0]["start"]
            if nxt - end < 0.2:
                end = nxt
        text = " ".join(w["text"] for w in g)
        f.write(f"{i + 1}\n{stamp(start)} --> {stamp(end)}\n{text}\n\n")

print("Subtitrlar:", len(groups))
print("Bir so'zli:", sum(len(g) == 1 for g in groups))
