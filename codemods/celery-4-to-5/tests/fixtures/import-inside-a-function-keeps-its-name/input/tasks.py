def register():
    from celery.task import task

    @task
    def ping():
        return "pong"

    return ping
