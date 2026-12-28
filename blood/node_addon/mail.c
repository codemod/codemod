/* Letters between two threads: Node.js's, and the engine's of one run. Blood
   shares memory only between tasks that one of its own calls started, and the
   callbacks of Node.js are separate calls. */
#include <pthread.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

typedef struct letter {
    struct letter *next;
    uint64_t kind;
    size_t size;
    uint8_t text[];
} letter;

typedef struct {
    letter *first, *last;
    int closed;
} box;

typedef struct {
    pthread_mutex_t lock;
    pthread_cond_t came;
    /* One for each reader. */
    box boxes[2];
    int holders;
    /* Promises that Node.js waits for; only its thread counts them. */
    int64_t promises;
} mail;

uint64_t codemod_mail_open(void) {
    mail *m = calloc(1, sizeof *m);
    pthread_mutex_init(&m->lock, NULL);
    pthread_cond_init(&m->came, NULL);
    /* The run's object, the engine, and what delivers to promises. */
    m->holders = 3;
    return (uint64_t)(uintptr_t)m;
}

/* A letter of its own, to give to `codemod_letter_free`. */
uint64_t codemod_letter(uint64_t kind, const uint8_t *text, size_t size) {
    letter *l = malloc(sizeof *l + size);
    l->next = NULL;
    l->kind = kind;
    l->size = size;
    if (size) memcpy(l->text, text, size);
    return (uint64_t)(uintptr_t)l;
}

void codemod_mail_post(uint64_t at, uint32_t reader, uint64_t posted) {
    mail *m = (mail *)(uintptr_t)at;
    letter *l = (letter *)(uintptr_t)posted;
    box *b = &m->boxes[reader];
    pthread_mutex_lock(&m->lock);
    if (b->last) b->last->next = l; else b->first = l;
    b->last = l;
    pthread_cond_broadcast(&m->came);
    pthread_mutex_unlock(&m->lock);
}

/* No more letters come for this reader. */
void codemod_mail_close(uint64_t at, uint32_t reader) {
    mail *m = (mail *)(uintptr_t)at;
    pthread_mutex_lock(&m->lock);
    m->boxes[reader].closed = 1;
    pthread_cond_broadcast(&m->came);
    pthread_mutex_unlock(&m->lock);
}

/* The first letter of a kind for this reader, waiting for one at most this
   long: 0 when none came, 1 when none will come any more. */
uint64_t codemod_mail_take(uint64_t at, uint32_t reader, uint64_t kind, uint64_t wait_ms) {
    mail *m = (mail *)(uintptr_t)at;
    box *b = &m->boxes[reader];
    uint64_t found = 0;
    struct timespec until;
    clock_gettime(CLOCK_REALTIME, &until);
    uint64_t nanos = (uint64_t)until.tv_nsec + wait_ms % 1000 * 1000000;
    until.tv_sec += (time_t)(wait_ms / 1000 + nanos / 1000000000);
    until.tv_nsec = (long)(nanos % 1000000000);
    pthread_mutex_lock(&m->lock);
    for (;;) {
        letter *before = NULL, *l = b->first;
        while (l && l->kind != kind) { before = l; l = l->next; }
        if (l) {
            if (before) before->next = l->next; else b->first = l->next;
            if (b->last == l) b->last = before;
            found = (uint64_t)(uintptr_t)l;
            break;
        }
        if (b->closed) { found = 1; break; }
        if (wait_ms == 0 || pthread_cond_timedwait(&m->came, &m->lock, &until) != 0) break;
    }
    pthread_mutex_unlock(&m->lock);
    return found;
}

int64_t codemod_mail_promises(uint64_t at, int64_t more) { return ((mail *)(uintptr_t)at)->promises += more; }

/* One of its holders needs it no more. */
void codemod_mail_leave(uint64_t at) {
    mail *m = (mail *)(uintptr_t)at;
    pthread_mutex_lock(&m->lock);
    int left = --m->holders;
    pthread_mutex_unlock(&m->lock);
    if (left) return;
    for (int i = 0; i < 2; i++) {
        for (letter *l = m->boxes[i].first, *next; l; l = next) { next = l->next; free(l); }
    }
    pthread_cond_destroy(&m->came);
    pthread_mutex_destroy(&m->lock);
    free(m);
}

uint64_t codemod_letter_kind(uint64_t at) { return ((letter *)(uintptr_t)at)->kind; }
uint64_t codemod_letter_size(uint64_t at) { return ((letter *)(uintptr_t)at)->size; }
/* Where its text is, until it is freed. */
uint64_t codemod_letter_text(uint64_t at) { return (uint64_t)(uintptr_t)((letter *)(uintptr_t)at)->text; }
void codemod_letter_free(uint64_t at) { free((letter *)(uintptr_t)at); }

/* Copy what is at an address. */
void codemod_copy(uint64_t at, size_t size, uint8_t *out) { if (size) memcpy(out, (const void *)(uintptr_t)at, size); }

/* Start `run(given)` on a thread of its own. */
int32_t codemod_thread_start(uint64_t run, uint64_t given) {
    pthread_t thread;
    pthread_attr_t kind;
    pthread_attr_init(&kind);
    pthread_attr_setdetachstate(&kind, PTHREAD_CREATE_DETACHED);
    /* As a program's first thread has. */
    pthread_attr_setstacksize(&kind, 8 << 20);
    int failed = pthread_create(&thread, &kind, (void *(*)(void *))(uintptr_t)run, (void *)(uintptr_t)given);
    pthread_attr_destroy(&kind);
    return failed;
}
