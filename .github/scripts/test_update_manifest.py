import base64
import tempfile
import unittest
from pathlib import Path

from update_manifest import manifest


def minisign(key: bytes) -> str:
    payload = base64.b64encode(b"Ed" + key + b"rest").decode()
    return base64.b64encode(f"untrusted comment: x\n{payload}\n".encode()).decode()


class Manifest(unittest.TestCase):
    def setUp(self) -> None:
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        self.sign("en-US", b"KEYKEY01")
        self.sign("es-ES", b"KEYKEY01")

    def sign(self, language: str, key: bytes) -> None:
        name = f"Sorteos by BS97_3.0.4_x64_{language}.msi.sig"
        (self.folder / name).write_text(minisign(key))

    def build(self, notes: str = "") -> dict:
        return manifest("3.0.4", notes, "me/app", minisign(b"KEYKEY01"), self.folder)

    def test_each_language_gets_its_installer(self) -> None:
        platforms = self.build()["platforms"]
        self.assertEqual(
            {name: entry["url"].rsplit("/", 1)[1] for name, entry in platforms.items()},
            {
                "windows-x86_64-en-US": "Sorteos.by.BS97_3.0.4_x64_en-US.msi",
                "windows-x86_64-es-ES": "Sorteos.by.BS97_3.0.4_x64_es-ES.msi",
            },
        )

    def test_notes_lose_their_markdown(self) -> None:
        notes = "Intro\n\n### Pull requests\n\n- Chat: faster ([#9](https://x/9))"
        self.assertEqual(self.build(notes)["notes"], "Intro\n• Chat: faster")

    def test_another_key_is_refused(self) -> None:
        self.sign("es-ES", b"KEYKEY02")
        with self.assertRaises(SystemExit):
            self.build()


if __name__ == "__main__":
    unittest.main()
