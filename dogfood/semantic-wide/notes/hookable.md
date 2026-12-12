# hookable (TS) 6815e4f — 9/10 on 24b7326 (same on 171cd09)
- q1 callers Hookable.removeHook: 90, 172, test 198, 202 ✓ (HookableCore's :277 correctly kept apart)
- q2 callers HookableCore.removeHook: 277 only ✓
- q3 callers callHookWith: 184, 191, test 374, 375, 454 ✓
- q4 callers flatHooks: 153, 169, utils 13, 26, test 225 ✓ (test imports through index.ts re-export)
- q5 callees addHooks: flatHooks + callback edge for the map arrow (this.hook is inside the arrow) ✓
- q6 callers HookableCore.callHook: test 13, 26, bench 20 ✓
- q7 def Hookable at test:39 → hookable.ts:20 ✓
- q8 sources event@222 → :206 ✓
- q9 uses _unreg@101 ✗ T7 (uses side): lists :111, which only the `_unreg = this.hook(...)` at :110 reaches.
  Fixture ts-uses-kill: uses of `let x = 1` also lists `g(x)` after `x = 2`; uses of the `x = 2` line is [].
- q10 callers callHooks: 308, utils 85, 99 ✓
