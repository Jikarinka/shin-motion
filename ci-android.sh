#!/bin/bash
export ANDROID_NDK_ROOT="${ANDROID_NDK_LATEST_HOME:-$ANDROID_NDK_HOME}"; export ANDROID_NDK_HOME="$ANDROID_NDK_ROOT"; export ANDROID_HOME="${ANDROID_HOME:-$ANDROID_SDK_ROOT}"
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
