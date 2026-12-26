"""Prints the shell line on stdin one command a line, `$(...)` apart from what holds it.

Quotes are kept with what they hold, so a `|` or `;` in a string splits nothing.
"""

import sys

text = sys.stdin.read()
done, stack = [], []
quote, now, i = "", "", 0
while i < len(text):
    c = text[i]
    if c == "\\" and quote != "'":
        pair = text[i : i + 2]
        now += " " if pair == "\\\n" else pair
        i += 2
        continue
    if (quote != "'" and text.startswith("$(", i)) or (not quote and c == "("):
        stack.append((now, quote))
        now, quote = "", ""
        i += 2 if c == "$" else 1
        continue
    if not quote and c == ")" and stack:
        done.append(now)
        now, quote = stack.pop()
        now += " "
    elif not quote and c in ";|&\n":
        done.append(now)
        now = ""
    else:
        if c in "'\"" and quote in ("", c):
            quote = "" if quote else c
        now += " " if c in "\n\t" else c
    i += 1
done += [now] + [held for held, _ in stack]
print("\n".join(done))
