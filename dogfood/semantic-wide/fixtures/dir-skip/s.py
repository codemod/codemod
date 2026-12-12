from build.m import f_build
from dist.m import f_dist
from target.m import f_target
from out.m import f_out
from vendor.m import f_vendor
from lib.m import f_lib


def use():
    f_build()
    f_dist()
    f_target()
    f_out()
    f_vendor()
    f_lib()
