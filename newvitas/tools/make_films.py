#!/usr/bin/env python3
"""Converts the game's own films (Data\\Video\\*.bik: Fallout 3's ending slides b01.bik ...
b21.bik, Broken Steel's "2 weeks later.bik", ...) into the files the Vita's film player reads,
for the films the scripts ask for (PlayBink): cooked/video/<name>.nvj, the pictures as JPEGs
(the layout of tools/make_intro_mjpeg.py), and cooked/video/<name>.ogg, the sound. <name> is the
file's name in lower case without ".bik". Personal use: the player's own files, never
distributed.

    python tools/make_films.py <ffmpeg.exe> <Data\\Video dir> <cooked dir> [fps] [quality] [names...]

fps (default 12: the ending is slides and narration) and quality (ffmpeg -q:v, 2 best to 31,
default 7) as make_intro_mjpeg.py. Without names every .bik in the folder but FNVIntro.bik (the
intro has its own tool) is converted; with names (b01 b17 ...) only those. A film already
converted is left alone (delete its .nvj to redo it).
"""
import glob
import os
import shutil
import struct
import subprocess
import sys
import tempfile

W, H = 480, 272


def convert(ffmpeg, src, out_dir, stem, fps, quality):
    nvj = os.path.join(out_dir, stem + ".nvj")
    ogg = os.path.join(out_dir, stem + ".ogg")
    if os.path.exists(nvj):
        print(f"{stem}: already there")
        return
    work = tempfile.mkdtemp(prefix="nvv-film-")
    try:
        subprocess.check_call([
            ffmpeg, "-v", "error", "-y", "-i", src, "-an",
            "-vf", f"fps={fps},scale={W}:{H}:force_original_aspect_ratio=decrease:flags=lanczos,pad={W}:{H}:(ow-iw)/2:(oh-ih)/2",
            "-q:v", quality, "-pix_fmt", "yuvj420p", os.path.join(work, "f%06d.jpg"),
        ])
        # The sound (none in a silent film: no .ogg then).
        subprocess.call([ffmpeg, "-v", "error", "-y", "-i", src, "-vn", "-ac", "2", "-ar", "44100", "-c:a", "libvorbis", "-q:a", "4", ogg])
        frames = sorted(glob.glob(os.path.join(work, "f*.jpg")))
        n = len(frames)
        table, data, off = [], [], 20 + 8 * n
        for f in frames:
            b = open(f, "rb").read()
            table.append(struct.pack("<II", off, len(b)))
            data.append(b)
            off += len(b)
        with open(nvj, "wb") as o:
            o.write(b"NVJ1" + struct.pack("<IIII", W, H, fps * 1000, n))
            o.write(b"".join(table))
            o.write(b"".join(data))
        sound = "with sound" if os.path.exists(ogg) and os.path.getsize(ogg) > 0 else "no sound"
        print(f"{stem}: {n} pictures at {fps} fps ({n / fps:.1f} s), {off / 1048576:.1f} MiB, {sound}")
    finally:
        shutil.rmtree(work, ignore_errors=True)


def main():
    if len(sys.argv) < 4:
        print(__doc__)
        sys.exit(1)
    ffmpeg, video, cooked = sys.argv[1], sys.argv[2], sys.argv[3]
    fps = int(sys.argv[4]) if len(sys.argv) > 4 else 12
    quality = sys.argv[5] if len(sys.argv) > 5 else "7"
    names = [n.lower().removesuffix(".bik") for n in sys.argv[6:]]
    out_dir = os.path.join(cooked, "video")
    os.makedirs(out_dir, exist_ok=True)
    # Once each (Windows matches *.bik and *.BIK alike).
    seen, films = set(), []
    for f in sorted(glob.glob(os.path.join(video, "*.bik")) + glob.glob(os.path.join(video, "*.BIK"))):
        if os.path.normcase(f) not in seen:
            seen.add(os.path.normcase(f))
            films.append(f)
    done = 0
    for src in films:
        stem = os.path.splitext(os.path.basename(src))[0].lower()
        if stem == "fnvintro" or (names and stem not in names):
            continue
        convert(ffmpeg, src, out_dir, stem, fps, quality)
        done += 1
    print(f"{done} film(s) in {out_dir}")


if __name__ == "__main__":
    main()
