from datetime import timedelta

REDIS = "redis://localhost:6379"

broker_url = REDIS + "/0"
result_backend = REDIS + "/1"
task_serializer = "json"
accept_content = ["json"]
timezone = "UTC"
worker_concurrency = 4
beat_schedule = {
    "cleanup": {"task": "proj.cleanup", "schedule": timedelta(hours=1)},
}
task_routes = {"proj.cleanup": {"queue": "slow"}}
task_default_queue = "default"
imports = ("proj.tasks",)
if REDIS.startswith("redis"):
    task_always_eager = False
