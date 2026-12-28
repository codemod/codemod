/* Blood cannot say where a function is, so this does: for Node.js, which wants
   to be told what to call. */
#include <stddef.h>
#include <stdint.h>

#define ADDRESS_OF(name)          \
    extern void name(void);       \
    uint64_t name##_address(void) { return (uint64_t)(uintptr_t)name; }

ADDRESS_OF(codemod_addon_call)
ADDRESS_OF(codemod_addon_deliver)
ADDRESS_OF(codemod_addon_engine)

/* What Node.js calls when an object is gone. */
extern void codemod_node_free(void *node);
extern void codemod_mail_close(uint64_t mail, uint32_t reader);
extern void codemod_mail_leave(uint64_t mail);

static void free_node(void *env, void *node, void *hint) {
    (void)env, (void)hint;
    codemod_node_free(node);
}
/* The run learns that nobody has it any more. */
static void free_run(void *env, void *mail, void *hint) {
    (void)env, (void)hint;
    codemod_mail_close((uint64_t)(uintptr_t)mail, 0);
    codemod_mail_leave((uint64_t)(uintptr_t)mail);
}
static void free_call(void *env, void *mail, void *hint) {
    (void)env, (void)hint;
    codemod_mail_leave((uint64_t)(uintptr_t)mail);
}
uint64_t codemod_addon_free_node_address(void) { return (uint64_t)(uintptr_t)free_node; }
uint64_t codemod_addon_free_run_address(void) { return (uint64_t)(uintptr_t)free_run; }
uint64_t codemod_addon_free_call_address(void) { return (uint64_t)(uintptr_t)free_call; }
