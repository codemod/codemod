# django-32-to-42

Moves Django 3.2 code off the APIs that Django 4.0 and 4.1 removed: `url()`, the `ugettext` family, `force_text`/`smart_text`, the `urlquote` helpers, `is_safe_url`, `NullBooleanField`, `default_app_config`, `Signal(providing_args=...)` and `get_random_string()` without a length. Each rewrite behaves the same on Django 3.2 and 4.2, so you can run it before you upgrade. Anything it can't move exactly, such as `request.is_ajax()`, is listed under `leftForReview` in the workflow output.

```python
# before
# polls/__init__.py
default_app_config = "polls.apps.PollsConfig"

# polls/models.py
from django.db import models
from django.dispatch import Signal
from django.utils.crypto import get_random_string
from django.utils.translation import ugettext_lazy as _

poll_closed = Signal(providing_args=["poll"])


class Poll(models.Model):
    question = models.CharField(_("question"), max_length=200)
    featured = models.NullBooleanField(_("featured"))

    def token(self):
        return get_random_string()

# polls/views.py
from django.http import HttpResponse
from django.utils.encoding import force_text
from django.utils.http import is_safe_url, urlquote
from django.utils.translation import ugettext, ungettext


def index(request):
    count = 3
    return HttpResponse(ungettext("%d poll", "%d polls", count) % count)


def detail(request, slug):
    return HttpResponse(force_text(ugettext("Poll %s") % slug))


def vote(request, poll_id):
    target = request.GET.get("next", "/")
    if not is_safe_url(target, allowed_hosts={request.get_host()}):
        target = "/"
    return HttpResponse(urlquote(target))

# polls/urls.py
from django.conf.urls import url

from . import views

urlpatterns = [
    url(r"^$", views.index, name="index"),
    url(r"^(?P<slug>[-a-zA-Z0-9_]+)/$", views.detail, name="detail"),
    url(r"^(?P<poll_id>[0-9]+)/vote/$", views.vote, name="vote"),
]

# urls.py
from django.conf.urls import include, url
from django.contrib import admin

urlpatterns = [
    url(r"^admin/", admin.site.urls),
    url(r"^polls/", include("polls.urls")),
]

# after
# polls/__init__.py is left empty

# polls/models.py
from django.db import models
from django.dispatch import Signal
from django.utils.crypto import get_random_string
from django.utils.translation import gettext_lazy as _

poll_closed = Signal()


class Poll(models.Model):
    question = models.CharField(_("question"), max_length=200)
    featured = models.BooleanField(_("featured"), null=True, blank=True)

    def token(self):
        return get_random_string(12)

# polls/views.py
from django.http import HttpResponse
from django.utils.encoding import force_str
from django.utils.http import url_has_allowed_host_and_scheme
from urllib.parse import quote
from django.utils.translation import gettext, ngettext


def index(request):
    count = 3
    return HttpResponse(ngettext("%d poll", "%d polls", count) % count)


def detail(request, slug):
    return HttpResponse(force_str(gettext("Poll %s") % slug))


def vote(request, poll_id):
    target = request.GET.get("next", "/")
    if not url_has_allowed_host_and_scheme(target, allowed_hosts={request.get_host()}):
        target = "/"
    return HttpResponse(quote(target))

# polls/urls.py
from django.urls import path, re_path

from . import views

urlpatterns = [
    path("", views.index, name="index"),
    path("<slug:slug>/", views.detail, name="detail"),
    re_path(r"^(?P<poll_id>[0-9]+)/vote/$", views.vote, name="vote"),
]

# urls.py
from django.urls import include, path
from django.contrib import admin

urlpatterns = [
    path("admin/", admin.site.urls),
    path("polls/", include("polls.urls")),
]
```

The "before" project was run on Django 3.2 and the "after" project on Django 4.2. Both pass `manage.py check`, load `PollsConfig`, give `featured` `null=True, blank=True`, answer the same five requests (including a 404 for `/polls/x7/vote/` and the unsafe `next=` redirect) with the same bodies, and reverse both URL names to the same paths. The "before" code doesn't import on 4.2.

## What it handles

- **`url()`** from `django.conf.urls` becomes `path()` when the regex is a plain string that starts with `^`, ends with `$` (or has no `$` when the view is `include(...)`, `admin.site.urls`, another `*.urls` or a list of patterns), and holds only literal characters and named groups that are exactly a path converter's own pattern: `[^/]+` → `<str:...>`, `[-a-zA-Z0-9_]+` in any order → `<slug:...>`, `.+` → `<path:...>`. Such a route matches the same URLs and passes the same strings to the view. Everything else becomes `re_path()` with the regex unchanged, including `[0-9]+`, `\d+` and UUID groups, because `<int:...>` and `<uuid:...>` hand the view an `int` or a `UUID` instead of a `str` (and `\d` also matches non-ASCII digits). Pass `--param typed-converters=true` to turn those groups into `<int:...>` and `<uuid:...>` too.
- `include` moves from `django.conf.urls` to `django.urls`, so the old import can go. `django.conf.urls.include` still works in 4.2; it's moved only to tidy the import.
- **Translation and encoding names**: `ugettext`, `ugettext_lazy`, `ugettext_noop`, `ungettext`, `ungettext_lazy` → `gettext`, `gettext_lazy`, `gettext_noop`, `ngettext`, `ngettext_lazy`; `force_text`, `smart_text` → `force_str`, `smart_str`. Aliases such as `ugettext_lazy as _` keep the alias. `translation.ugettext(...)` through the module is renamed too.
- **`django.utils.http`**: `urlquote`, `urlquote_plus`, `urlunquote`, `urlunquote_plus` → `quote`, `quote_plus`, `unquote`, `unquote_plus` from `urllib.parse`, which Django 3.2's versions only wrapped. `is_safe_url` → `url_has_allowed_host_and_scheme`, the same function under its new name.
- Uses of a renamed import are renamed. When the new name is already taken in the file, or the old one is rebound, the import becomes `gettext as ugettext` and the uses stay. An import inside a function, `if` or `try` always keeps its local name that way (`from urllib.parse import quote as urlquote`).
- **`NullBooleanField`**: `models.NullBooleanField(...)` and an imported `NullBooleanField(...)` → `BooleanField(..., null=True, blank=True)`. `NullBooleanField` set both, whatever was passed, so any `null=` or `blank=` given is dropped. Multi-line calls stay one argument per line.
- **`default_app_config`** in an app's `__init__.py` is removed when it names a class in that package's own `apps.py`, that class subclasses `AppConfig` directly, and it is the only config Django 3.2 would find there: no other class with a `Config` base, no imported `*Config`, and no `default = False`. Django 3.2 then picks the same class by itself.
- `Signal(providing_args=[...])` → `Signal()`. The argument only documented the signal.
- `get_random_string()` with no length → `get_random_string(12)`, the default Django 4.0 removed.
- Imports are rebuilt in place, keeping an alphabetical list alphabetical. A new module's import goes right after the line its names came from. A file whose only line was `default_app_config` is left empty.

Running it twice changes nothing. `node_modules`, virtualenvs, `site-packages`, `build` and `dist` are skipped, and the `NullBooleanField` rule skips `migrations/`.

## What it leaves for review

Listed under `leftForReview`, with the reason, and left as they are:

- `request.is_ajax()`, removed in 4.0. Replace it with `request.headers.get("x-requested-with") == "XMLHttpRequest"` where the object is a request, or drop the check.
- `default_app_config` that the codemod can't prove redundant: the config subclasses another config (`class CatalogueConfig(OscarConfig)`), `apps.py` has several configs or imports one, the class has `default = False`, there is no `apps.py`, or the path points outside the package. Django 4.1 ignores the setting, so for these set `default = True` on the config you want, or name the config class in `INSTALLED_APPS`.
- `url` used as a value (`route = url`), a regex passed as `regex=`, and `url` or `re_path` names already taken in the file.
- Removed names reached through another module (`http.urlquote`, `urls.url`), imports with a comment inside them, and imports inside a block that mix names going to different modules.
- `NullBooleanField` used without a call, or called with `*args`, `**kwargs` or a comment in its arguments.
- `get_random_string` passed as a value, such as `default=get_random_string`, which Django 4 calls without a length.

## What it doesn't touch

- **Migrations.** Django 4.x still ships `NullBooleanField` for historical migrations, and existing migration files must keep describing the old state, so files under `migrations/` keep it. Run `manage.py makemigrations` after the codemod: each changed field gets an `AlterField` to `BooleanField(null=True, blank=True)`, which changes no column on PostgreSQL, MySQL or SQLite.
- `forms.NullBooleanField`, which Django 4 still has.
- The result needs Django 3.2 or later: `url_has_allowed_host_and_scheme` arrived in 3.0, and apps without `default_app_config` are only picked up automatically from 3.2.
- Templates, such as `{% ifequal %}` and `{% ifnotequal %}` (removed in 4.0), and settings, such as `USE_L10N` and `DEFAULT_HASHING_ALGORITHM`.
- Other 4.x changes: middleware built without `get_response`, `assertFormError` taking the response, related managers on unsaved instances raising in 4.1, `django.utils.timezone.utc`, `pytz` no longer installed with Django, and imports removed before 3.2 such as `django.db.models.FieldDoesNotExist`.
- Import order and line length: `from urllib.parse import ...` lands next to the Django import it replaced, and `null=True, blank=True` can make a line long. Run your import sorter and formatter afterwards.

## Validation

Run on three open-source Django projects at a release tag, each with a second run on the result. Tests ran on SQLite with the project's own dependencies; the 4.2 virtualenvs had the same packages with Django 4.2 (and newer `sorl-thumbnail` and `pytz` for Oscar).

| Project | Files changed | Rewritten | Left for review | Result |
| --- | --- | --- | --- | --- |
| pennersr/django-allauth 0.40.0 `edb9a3f` | 21 | 66: 34 `path()`, 4 `re_path()`, 4 `include` moves, 14 `providing_args`, 3 `default_app_config`, 4 translation/encoding imports inside `if`/`try`, `is_safe_url`, `urlquote`, `get_random_string()` | 1 `is_ajax()` | Django 2.2 before (0.40 doesn't import on 3.2): 468 tests, 5 failing (CERN and OpenID tests that need the network). Django 4.2 after, with 12 lines changed by hand (the reported `is_ajax()`, the `FieldDoesNotExist` import removed in 3.1, and 10 test lines building middleware without `get_response`): 468 tests, the same 5 failing. `check`: no errors. `makemigrations --check`: no changes. Second run: 0 files. |
| django-helpdesk 0.3.4 `3ed6c68` | 17 | 83: 36 `path()`, 21 `re_path()` (17 of them `[0-9]+` groups, `path()` with `typed-converters`), 2 `include` moves, 15 `ugettext`/`ugettext_lazy`, 8 `force_text`/`smart_text`, `urlquote` | none | Django 3.2: 105 tests, 18 failing before and after the codemod, from dependencies newer than 0.3.4 was written for. Django 4.2 after, with 34 `{% ifequal %}`/`{% ifnotequal %}` tags in 8 templates changed by hand: the same 105 tests and 18 failures. `check`: no issues. `makemigrations --check`: no changes. Second run: 0 files. |
| django-oscar 3.1 `04dd391` | 1 | 1 `is_safe_url` | 40 `default_app_config`: 39 configs that subclass `OscarConfig`, 1 pointing at `oscar.config.Shop` | Django 3.2: 1415 tests, the same 14 failing before and after the codemod. Django 4.2 after: 111 failing, almost all from 4.1's related managers on unsaved instances; one is `AppConfig.create("oscar.apps.customer")` no longer using `default_app_config`, which is the reported case. `makemigrations --check` reports one `AlterField` for `value_boolean` in the test site's catalogue app, the same on 3.2 before the codemod. Second run: 0 files. |

`forms.NullBooleanField` in Oscar's dashboard forms and `NullBooleanField` in its migrations were left alone, and its test databases are still built from those migrations on 4.2. The fixtures' expected files all parse under Python.

### Compared with django-upgrade

[django-upgrade](https://github.com/adamchainz/django-upgrade) 1.33.0 with `--target-version 4.2` was run on the same three checkouts. On the shared rules the results match, with these differences:

- django-upgrade turns `[0-9]+` groups into `<int:...>` by default; here that's opt-in with `typed-converters`. It keeps `url(r"^admin/", admin.site.urls)` as `re_path`, and this codemod makes it `path("admin/", ...)`.
- It removes every `default_app_config`. In Oscar that removed all 40, and on Django 3.2 the test run went from 14 to 16 failures, one of them the `AppConfig.create("oscar.apps.customer")` test. This codemod removes only the ones Django 3.2 would replace with the same class, and reports the rest.
- In a function-level import it renames the uses; this codemod keeps the local name with an alias. In allauth's Python 2 branch it rebinds `ugettext` to `gettext`, and this codemod keeps the name bound.
- It writes `get_random_string(length=12)`; this codemod writes `get_random_string(12)`.
- It also has fixers outside this codemod's scope: `admin.register` decorators, `USE_L10N` and other settings, `assertFormError`, `request.headers`, and removal of `django.VERSION` branches. Neither tool rewrites `request.is_ajax()`, middleware without `get_response`, or templates.

## Development

```bash
pnpm install --ignore-workspace
pnpm test                    # workflow fixtures, then a second run on each expected tree
pnpm run check-types
npx codemod jssg test --callback -l python src/scripts/migrate.ts tests/fixtures
npx codemod workflow validate -w src/workflow.ts
CODEMOD_UPDATE_FIXTURES=1 pnpm test   # update expected files after a change, then review them
```

Each directory in `tests/fixtures` holds one rule, with `input`, `expected` and the `data.json` that `codemod jssg test` checks. `tests/project-fixtures` hold cases that need the whole project, such as `default_app_config` checked against `apps.py` or the `typed-converters` parameter, and only the workflow runs them.
