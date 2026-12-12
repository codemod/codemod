from distutils.version import LooseVersion

import numpy

NEW_NUMPY = LooseVersion(numpy.__version__) >= LooseVersion("1.20")
