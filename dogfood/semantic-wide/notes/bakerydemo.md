# wagtail bakerydemo b9db427 (Django/Wagtail app, venv -r requirements/base.txt) WALL 0.3s
q1 callers BlogIndexPage.get_posts ✓ 224, 243 (tests.py:49,53 call it on `root.add_child(...)`, whose return type the installed treebeard does not declare, so no caller is expected) | q2 entry search view ✓ http "path search/" from the root URLconf | q3 entry load_initial_data handle ✓ cli "manage.py load_initial_data" | q6 def BlogPage in search/views.py ✓ blog/models.py:54 | q7 callees get_child_tags ✓ get_posts | q9 entry reset_admin_password handle ✓ | q10 def api_router in urls.py ✓ api.py:10
q4 refs get_posts WRONG: only the def; misses `self.get_posts(...)` at 224 and 243 that callers finds (P7).
q5 sources posts@238 (`return posts`) WRONG: 235 only, misses `posts = posts.filter(tags=tag)` at 237 inside `if tag:` (P2).
q8 callers BlogPage.authors = 0. GAP: the one call, base/models.py:167 `page.authors()`, is on `BlogPage.objects.filter(...).first()`; without django-stubs the manager is untyped.
ENTRY 6 (cli 5 management commands, http 1). join register_snippet($C) -> class $C ✓ 2.
Tally 7/10 + 1 gap.
