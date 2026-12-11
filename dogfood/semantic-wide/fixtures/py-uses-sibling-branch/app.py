def build(flag):
    if flag:
        cmd = "group"
        print(cmd)
        return cmd
    elif flag is None:
        cmd = "single"
        print(cmd)
        return cmd
    return ""
