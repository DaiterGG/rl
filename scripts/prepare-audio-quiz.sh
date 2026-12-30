#!/usr/bin/env bash

set -euo pipefail

DATA_DIR="${AUDIO_DATA_DIR:-$HOME/Work/free-cc-wav-sampler}"

if ! command -v ffmpeg >/dev/null 2>&1; then
    echo "ffmpeg is required to encode the MP3 quiz files." >&2
    exit 1
fi

shopt -s nullglob
sources=("$DATA_DIR"/*.wav)
if ((${#sources[@]} == 0)); then
    echo "No WAV tracks found in '$DATA_DIR'." >&2
    exit 1
fi

output_dir="$DATA_DIR/quiz/audio"
mkdir -p "$output_dir"

for source in "${sources[@]}"; do
    filename="${source##*/}"
    track_id="${filename%%-*}"
    for bitrate in 320 192 128 64; do
        output="$output_dir/$track_id-$bitrate.mp3"
        temporary="$output_dir/.$track_id-$bitrate.tmp.mp3"
        if [[ -s "$output" ]]; then
            echo "Already encoded: $track_id at $bitrate kbps"
            continue
        fi

        echo "Encoding track $track_id at $bitrate kbps"
        ffmpeg -nostdin -hide_banner -loglevel error -y \
            -i "$source" -map_metadata -1 -vn \
            -codec:a libmp3lame -b:a "${bitrate}k" "$temporary"
        mv -- "$temporary" "$output"
    done
done

echo "MP3 quiz audio is ready in '$output_dir'."
