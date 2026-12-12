from datetime import timedelta

REDIS = "redis://localhost:6379"

BROKER_URL = REDIS + "/0"
CELERY_RESULT_BACKEND = REDIS + "/1"
CELERY_TASK_SERIALIZER = "json"
CELERY_ACCEPT_CONTENT = ["json"]
CELERY_TIMEZONE = "UTC"
CELERYD_CONCURRENCY = 4
CELERYBEAT_SCHEDULE = {
    "cleanup": {"task": "proj.cleanup", "schedule": timedelta(hours=1)},
}
CELERY_ROUTES = {"proj.cleanup": {"queue": "slow"}}
CELERY_DEFAULT_QUEUE = "default"
CELERY_IMPORTS = ("proj.tasks",)
if REDIS.startswith("redis"):
    CELERY_ALWAYS_EAGER = False
