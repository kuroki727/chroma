#!/usr/bin/env python3
"""Exercise the colorscheme and file watcher in two isolated Neovim processes."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
ENGINE = Path(sys.argv[1] if len(sys.argv) > 1 else ROOT / "target/debug/chroma").resolve()


def contrast(first, second):
    def luminance(rgb):
        channels = [(rgb >> shift & 255) / 255 for shift in (16, 8, 0)]
        linear = [value / 12.92 if value <= 0.04045 else ((value + 0.055) / 1.055) ** 2.4
                  for value in channels]
        return sum(value * weight for value, weight in zip(linear, (0.2126, 0.7152, 0.0722)))
    dark, light = sorted(map(luminance, (first, second)))
    return (light + 0.05) / (dark + 0.05)


def check():
    with tempfile.TemporaryDirectory(prefix="chroma-nvim-") as directory:
        root = Path(directory)
        config = root / "config"
        state = root / "state"
        palette = config / "generated/neovim/palette.json"
        env = os.environ | {"XDG_CONFIG_HOME": str(config), "XDG_STATE_HOME": str(state),
                            "XDG_DATA_HOME": str(root / "data"), "XDG_CACHE_HOME": str(root / "cache")}
        editors = [root / f"editor{i}.sock" for i in range(2)]

        def engine(*args, data=None):
            return subprocess.check_output(
                [str(ENGINE), "--config-dir", str(config), "--state-dir", str(state), *args],
                input=data, env=env)

        def remote(socket, expr):
            return subprocess.run(
                ["nvim", "--server", str(socket), "--remote-expr", expr],
                env=env, text=True, capture_output=True, timeout=4, check=True).stdout.strip()

        processes = []
        try:
            for index, socket in enumerate(editors):
                runtime = json.dumps(str(ROOT / "contrib/neovim"))
                previous = ["habamax", "retrobox"][index]
                processes.append(subprocess.Popen(
                    ["nvim", "--clean", "-n", "--headless", "--listen", str(socket),
                     "+set termguicolors", f"+colorscheme {previous}", "+call setline(1, 'unsaved')",
                     f"+lua vim.opt.rtp:prepend({runtime}); require('chroma').setup({{path = {json.dumps(str(palette))}}})"],
                    env=env, stderr=subprocess.PIPE))
            for _ in range(100):
                if all(socket.exists() for socket in editors):
                    break
                time.sleep(0.03)
            else:
                raise AssertionError("Neovim failed to listen")

            def assert_colors(schemes, expected=None):
                expression = """luaeval("vim.json.encode({vim.g.colors_name,
                  vim.api.nvim_get_hl(0, {name='Normal'}).bg,
                  vim.g.terminal_color_0 or '', vim.api.nvim_get_current_line(), vim.bo.modified})")"""
                deadline = time.monotonic() + 4
                while time.monotonic() < deadline:
                    current = [json.loads(remote(socket, expression.replace("\n", ""))) for socket in editors]
                    if [value[0] for value in current] == schemes and (
                        expected is None or all(value[1:3] == expected for value in current)
                    ):
                        assert all(value[3:] == ["unsaved", True] for value in current), current
                        return
                    time.sleep(0.03)
                raise AssertionError(f"Expected {schemes} / {expected}, received {current}")

            assert_colors(["habamax", "retrobox"])
            for index, preset in enumerate(("field-notes", "old-paper")):
                data = engine("desktop", "render", "--mode", "preset", "--preset", preset)
                engine("neovim", "apply", data=data)
                document = json.loads(data)
                expected = [int(document["colors"]["background"][1:], 16), document["ansi"][0]]
                assert_colors(["chroma", "chroma"], expected)
                for group, surface in (("Comment", "Normal"), ("Statement", "CursorLine"),
                                       ("Function", "CursorLine"), ("DiagnosticError", "Normal"),
                                       ("FloatTitle", "NormalFloat"), ("Visual", "Visual"),
                                       ("IncSearch", "IncSearch"), ("PmenuSel", "PmenuSel"),
                                       ("StatusLine", "StatusLine")):
                    def hl(name, attr):
                        expr = f"""luaeval("vim.api.nvim_get_hl(0, {{name='{name}'}}).{attr}")"""
                        return int(remote(editors[0], expr))
                    assert contrast(hl(group, "fg"), hl(surface, "bg")) >= 4.5, (preset, group)
                if index == 0:
                    dark = expected

            original = palette.read_bytes()
            staging = palette.with_name("staging")
            for contents in (b"{broken", original):
                staging.write_bytes(contents)
                staging.chmod(0o600)
                staging.replace(palette)
                time.sleep(0.2)
                assert_colors(["chroma", "chroma"], expected)

            engine("neovim", "disable")
            assert_colors(["habamax", "retrobox"])
            engine("neovim", "rollback")
            assert_colors(["chroma", "chroma"], expected)
            engine("neovim", "rollback")
            assert_colors(["chroma", "chroma"], dark)
            engine("neovim", "rollback")
            assert_colors(["habamax", "retrobox"])
        finally:
            for socket, process in zip(editors, processes):
                try:
                    remote(socket, """execute('qa!')""")
                except subprocess.CalledProcessError:
                    pass  # The server may exit before it sends the response.
                finally:
                    if process.poll() is None:
                        process.terminate()
                    _, errors = process.communicate(timeout=4)
                    assert not errors, errors.decode()


if __name__ == "__main__":
    check()
    print("Neovim: two instances, light/dark, malformed input, disable, rollback and unsaved buffers passed.")
