def top_plain(s):
    end = s.find(";")
    while end > 0:
        end = s.find(";", end + 1)
    return end


def top_tuple(s):
    end = s.find(";")
    ind = 0
    while end > 0:
        end, ind = ind, s.find(";", end + 1)
    return end


def nested_plain(s):
    start = 0
    while start < len(s):
        end = s.find(";", start)
        while end > 0:
            end = s.find(";", end + 1)
        print(end)
        start = end + 1


def nested_tuple(s):
    start = 0
    while start < len(s):
        end = s.find(";", start)
        ind = start
        while end > 0:
            end, ind = ind, s.find(";", end + 1)
        print(end)
        start = end + 1


def nested_break(s):
    start = 0
    while start < len(s):
        end = s.find(";", start)
        ind = start
        while end > 0:
            if end % 2 == 0:
                break
            end, ind = ind, s.find(";", end + 1)
        print(end)
        start = end + 1


def for_in_while(s, parts):
    start = 0
    while start < len(s):
        end = s.find(";", start)
        for p in parts:
            end = s.find(p, end)
        print(end)
        start = end + 1
