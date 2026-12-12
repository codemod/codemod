from distutils.sysconfig import get_config_var, get_python_inc, get_python_lib
from distutils.util import get_platform

site_packages = get_python_lib()
extensions = get_python_lib(plat_specific=True)
headers = get_python_inc()
suffix = get_config_var("EXT_SUFFIX")
platform = get_platform()
