import sys
import tempfile
import unittest
from pathlib import Path

from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'gnome'))
from convert import convert_all


class GnomeConvertTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.folder = Path(temp.name).resolve()

    def image(self, name):
        path = self.folder / name
        Image.new('RGB', (8, 8), 'orange').save(path)
        return path

    def test_converts_beside_original_and_keeps_it(self):
        source = self.image('férias de verão.png')
        before = source.read_bytes()
        outputs, errors = convert_all([str(source)], 'JPEG')
        self.assertEqual(errors, [])
        self.assertEqual([Path(p).parent for p in outputs], [self.folder])
        self.assertEqual(Path(outputs[0]).suffix, '.jpg')
        self.assertEqual(source.read_bytes(), before)

    def test_one_bad_file_does_not_stop_the_others(self):
        bad = self.folder / 'bad.png'
        bad.write_bytes(b'not an image')
        outputs, errors = convert_all([str(bad), str(self.image('good.png'))], 'JPEG')
        self.assertEqual(len(outputs), 1)
        self.assertEqual(len(errors), 1)
        self.assertIn('bad.png', errors[0])

    def test_merge_sends_all_paths_in_one_job(self):
        jobs = []
        convert_all(['/a.pdf', '/b.pdf'], 'Merge PDFs', run=lambda job: jobs.append(job) or [])
        self.assertEqual([job['paths'] for job in jobs], [['/a.pdf', '/b.pdf']])


if __name__ == '__main__':
    unittest.main()
