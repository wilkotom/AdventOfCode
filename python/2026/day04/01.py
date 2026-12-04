import sys

instrs = []
final = ""
for instr in sys.stdin:
    instr = instr.strip()
    instrs += [instr]
    final += instr

instrs += [final]

counting = lambda max, jump, start: [out := [0], [out.__iadd__([v + jump]) for v in out if max - v > start], out][-1]
vals = lambda g: sum((1 for _ in g))

solutions =[]

for glyphs in instrs:
    window = 0
    max_window = vals(glyphs)
    winning_window = max_window
    for window in [w for w in counting(max_window,1,1) if w]:
        subgroups = [glyphs[i:i+window] for i in counting(vals(glyphs), window,0) if glyphs[i:i+window]]
        found = 1
        for i in counting(vals(subgroups) - 1, 1, 0):
            if found:
                for j in [j for j in counting(vals(subgroups) - 1, 1, 0) if j > i]:
                    if found:
                        for (l,r) in zip(subgroups[i], subgroups[j]):
                            if l != r and not (l == '?' or r == '?'):
                                found = 0
        if found:
            winning_window = min(winning_window, window)
    solutions += [winning_window]

sols = vals(solutions)
print(sum(solutions[:sols-1]), solutions[sols-1])

