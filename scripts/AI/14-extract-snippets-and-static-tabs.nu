#!/usr/bin/env nu
# Description: Extracts static ShowcaseTabs code snippets into showcase/assets/snippets/*.rs
#              and converts props: vec![...] to static slices props: &[...].
# Usage: nu scripts/AI/14-extract-snippets-and-static-tabs.nu
# Reused modules: none

def main [] {
    mkdir "showcase/assets/snippets"
    python3 -c '
import os, re, glob

os.makedirs("showcase/assets/snippets", exist_ok=True)
files = sorted(glob.glob("showcase/src/pages/*.rs"))
total_snippets = 0
total_bytes = 0

def parse_rust_string(s, idx):
    # s[idx] is start of string literal: "...", r"...", r#"..."#, etc.
    n = len(s)
    if s[idx] == "\"":
        i = idx + 1
        out = []
        while i < n:
            c = s[i]
            if c == "\\":
                i += 1
                if i >= n: break
                esc = s[i]
                if esc == "n": out.append("\n")
                elif esc == "t": out.append("\t")
                elif esc == "r": out.append("\r")
                elif esc == "\\": out.append("\\")
                elif esc == "\"": out.append("\"")
                elif esc == "\x27": out.append("\x27")
                else: out.append("\\" + esc)
                i += 1
            elif c == "\"":
                return "".join(out), i + 1
            else:
                out.append(c)
                i += 1
    elif s[idx] == "r":
        i = idx + 1
        hashes = 0
        while i < n and s[i] == "#":
            hashes += 1
            i += 1
        if i < n and s[i] == "\"":
            i += 1
            end_delim = "\"" + ("#" * hashes)
            end_pos = s.find(end_delim, i)
            if end_pos != -1:
                return s[i:end_pos], end_pos + len(end_delim)
    return None, idx

for path in files:
    page = os.path.splitext(os.path.basename(path))[0]
    with open(path, "r") as f:
        src = f.read()

    if "ShowcaseTabs" not in src:
        continue

    # 1. Convert props: vec![ -> props: &[
    new_src = re.sub(r"\bprops:\s*vec!\[", "props: &[", src)

    # 2. Find ShowcaseTabs { ... } blocks and extract code: "..." / r#"..."#
    out = []
    pos = 0
    snip_idx = 0
    while True:
        m = re.search(r"\bcode:\s*", new_src[pos:])
        if not m:
            out.append(new_src[pos:])
            break
        abs_start = pos + m.start()
        val_start = pos + m.end()
        # Check if ShowcaseTabs appears before this code: field
        if "ShowcaseTabs" not in new_src[:abs_start]:
            out.append(new_src[pos:val_start])
            pos = val_start
            continue

        if val_start < len(new_src) and (new_src[val_start] == "\"" or new_src[val_start:val_start+2] in ("r\"", "r#")):
            parsed, val_end = parse_rust_string(new_src, val_start)
            if parsed is not None:
                # Check optional .to_string() / .into()
                rest_m = re.match(r"\s*\.(to_string|into)\(\)", new_src[val_end:])
                if rest_m:
                    val_end += rest_m.end()
                snip_idx += 1
                fname = f"{page}_{snip_idx}.rs"
                fpath = os.path.join("showcase/assets/snippets", fname)
                with open(fpath, "w") as sf:
                    sf.write(parsed.strip("\n") + "\n")
                total_snippets += 1
                total_bytes += len(parsed)
                out.append(new_src[pos:abs_start])
                out.append(f"snippet: \"{fname}\"")
                pos = val_end
                continue

        # Dynamic code: expr (e.g. format!(...)) -> wrap in Some(...) if not already Some(...)
        if not new_src[val_start:].startswith("Some("):
            # Leave as-is if already handled or handle simple cases
            out.append(new_src[pos:val_start])
            pos = val_start
        else:
            out.append(new_src[pos:val_start])
            pos = val_start

    final_src = "".join(out)
    if final_src != src:
        with open(path, "w") as f:
            f.write(final_src)

print(f"Extracted {total_snippets} .rs snippets ({total_bytes} bytes) into showcase/assets/snippets/")
'
}
