#!/usr/bin/env python3

import argparse
import os
import re
import shutil
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import unquote, urlsplit


APP_DIR = Path(__file__).resolve().parents[1] / "audio-quiz"
RANGE_PATTERN = re.compile(r"bytes=(\d*)-(\d*)$")


class QuizHandler(SimpleHTTPRequestHandler):
    def __init__(self, *args, data_dir, **kwargs):
        self.data_dir = data_dir
        self.range_length = None
        super().__init__(*args, directory=str(APP_DIR), **kwargs)

    def translate_path(self, path):
        request_path = unquote(urlsplit(path).path)
        parts = [part for part in request_path.split("/") if part]
        if parts and parts[0] in {"audio", "wav"}:
            base = self.data_dir / ("quiz/audio" if parts[0] == "audio" else "")
            candidate = base.joinpath(*parts[1:]).resolve()
            if candidate != base and base.resolve() not in candidate.parents:
                return os.path.join(os.devnull, "blocked")
            return str(candidate)
        return super().translate_path(path)

    def send_head(self):
        path = self.translate_path(self.path)
        if os.path.isdir(path):
            if Path(path).resolve() == APP_DIR.resolve():
                path = os.path.join(path, "index.html")
            else:
                self.send_error(404, "Directory listing is disabled")
                return None

        try:
            file_handle = open(path, "rb")
        except OSError:
            self.send_error(404, "File not found")
            return None

        file_size = os.fstat(file_handle.fileno()).st_size
        start = 0
        end = file_size - 1
        range_header = self.headers.get("Range")
        partial = False

        if range_header:
            match = RANGE_PATTERN.fullmatch(range_header.strip())
            if not match or "," in range_header:
                file_handle.close()
                self.send_range_error(file_size)
                return None
            first, last = match.groups()
            if not first and not last:
                file_handle.close()
                self.send_range_error(file_size)
                return None
            if not first:
                suffix_length = int(last)
                if suffix_length <= 0:
                    file_handle.close()
                    self.send_range_error(file_size)
                    return None
                start = max(file_size - suffix_length, 0)
            else:
                start = int(first)
                if last:
                    end = int(last)
            if start >= file_size or end < start:
                file_handle.close()
                self.send_range_error(file_size)
                return None
            end = min(end, file_size - 1)
            partial = True

        self.range_length = end - start + 1
        file_handle.seek(start)
        self.send_response(206 if partial else 200)
        content_type = "audio/wav" if path.lower().endswith(".wav") else self.guess_type(path)
        self.send_header("Content-type", content_type)
        self.send_header("Content-Length", str(self.range_length))
        self.send_header("Accept-Ranges", "bytes")
        self.send_header("Last-Modified", self.date_time_string(os.path.getmtime(path)))
        if partial:
            self.send_header("Content-Range", f"bytes {start}-{end}/{file_size}")
        self.end_headers()
        return file_handle

    def send_range_error(self, file_size):
        self.send_response(416)
        self.send_header("Content-Range", f"bytes */{file_size}")
        self.end_headers()

    def copyfile(self, source, outputfile):
        if self.range_length is None:
            shutil.copyfileobj(source, outputfile)
            return

        remaining = self.range_length
        while remaining:
            chunk = source.read(min(64 * 1024, remaining))
            if not chunk:
                break
            outputfile.write(chunk)
            remaining -= len(chunk)


def main():
    parser = argparse.ArgumentParser(description="Serve the local audio bitrate quiz.")
    parser.add_argument("--host", default="127.0.0.1")
    parser.add_argument("--port", type=int, default=8000)
    parser.add_argument(
        "--data-dir",
        type=Path,
        default=Path(os.environ.get("AUDIO_DATA_DIR", Path.home() / "Work/free-cc-wav-sampler")),
        help="Directory containing the ten WAVs and the generated quiz/audio folder.",
    )
    args = parser.parse_args()
    data_dir = args.data_dir.expanduser().resolve()

    if not data_dir.is_dir():
        parser.error(f"Audio dataset directory does not exist: {data_dir}")

    handler = partial(QuizHandler, data_dir=data_dir)
    server = ThreadingHTTPServer((args.host, args.port), handler)
    print(f"Listening Lab: http://{args.host}:{args.port}/")
    print(f"Audio dataset: {data_dir}")
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print("\nStopping Listening Lab.")
    finally:
        server.server_close()


if __name__ == "__main__":
    main()
