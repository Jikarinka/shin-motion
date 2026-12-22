#!/bin/bash
cargo apk build --lib > log.txt 2>&1
code=$?
tail -5 log.txt
if [ $code -ne 0 ]; then
  python3 - <<'PY'
import re
t = open("log.txt", errors="ignore").read()
m = [x.start() for x in re.finditer(r"^\s*(error|Error|thread .* panicked)", t, re.M)]
s = t[m[0]:m[0] + 2500] if m else t[-2500:]
print("::error::" + s.replace("%", "%25").replace("\r", "").replace("\n", "%0A"))
PY
  exit 1
fi
