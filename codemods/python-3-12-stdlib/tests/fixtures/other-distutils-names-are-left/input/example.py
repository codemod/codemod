import distutils.util
from distutils import log
from distutils.util import convert_path

log.info("building %s", convert_path("src/example"))
platform = distutils.util.get_platform()
