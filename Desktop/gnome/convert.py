"""Run one wheel drop through the app's own engine, then notify. No Qt."""
import json
import shutil
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from runner import run_job


def convert_all(paths, target, run=run_job):
    """Same grouping and error handling as app.Batch.run."""
    outputs, errors = [], []
    options = {'output': '', 'width': 0, 'rotation': 0, 'ffmpeg': shutil.which('ffmpeg') or ''}
    for group in [paths] if target == 'Merge PDFs' else [[p] for p in paths]:
        try:
            outputs.extend(run(dict(paths=group, target=target, **options)))
        except Exception as error:
            errors.append(f'{Path(group[0]).name}: {error}')
    return outputs, errors


def notify(title, body):
    # Notification bodies are parsed as markup; file names must not be.
    body = body.replace('&', '&amp;').replace('<', '&lt;').replace('>', '&gt;')
    try:
        subprocess.run(['notify-send', '--app-name=Roda conversora', '--', title, body], timeout=10)
    except (OSError, subprocess.TimeoutExpired):
        print(title, body, file=sys.stderr)


def main():
    try:
        job = json.load(sys.stdin)
        outputs, errors = convert_all(job['paths'], job['target'])
    except Exception as error:
        outputs, errors = [], [str(error)]
    if errors:
        notify(f'Falha em {len(errors)} conversão(ões), {len(outputs)} arquivo(s) criado(s)', '\n'.join(errors[:3]))
    else:
        notify('Conversão concluída', '\n'.join(Path(p).name for p in outputs[:5]))
    return 1 if errors else 0


if __name__ == '__main__':
    raise SystemExit(main())
