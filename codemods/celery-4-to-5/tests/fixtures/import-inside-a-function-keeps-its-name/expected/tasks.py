def register():
    from celery import shared_task as task

    @task
    def ping():
        return "pong"

    return ping
