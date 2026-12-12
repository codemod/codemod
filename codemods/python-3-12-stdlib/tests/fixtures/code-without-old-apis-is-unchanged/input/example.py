from datetime import UTC, datetime
import shutil


def now():
    return datetime.now(UTC)


docker = shutil.which("docker")
