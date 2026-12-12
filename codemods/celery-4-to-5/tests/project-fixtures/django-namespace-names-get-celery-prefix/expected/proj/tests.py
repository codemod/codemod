from django.conf import settings
from django.test import TestCase, override_settings


@override_settings(CELERY_TASK_ALWAYS_EAGER=True)
class TasksTest(TestCase):
    def test_eager(self):
        self.assertTrue(settings.CELERY_TASK_ALWAYS_EAGER)
        self.assertTrue(getattr(settings, "CELERY_BROKER_URL", None))
