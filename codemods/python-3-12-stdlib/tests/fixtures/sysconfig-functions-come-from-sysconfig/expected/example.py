import sysconfig

site_packages = sysconfig.get_paths()["purelib"]
extensions = sysconfig.get_paths()["platlib"]
headers = sysconfig.get_paths()["include"]
suffix = sysconfig.get_config_var("EXT_SUFFIX")
platform = sysconfig.get_platform()
