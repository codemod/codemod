# commander.js (JavaScript, checkJs) @ 1000d99: 8/10 on 666ca9d44

| q | api | target | answer | verdict |
|---|---|---|---|---|
| q1 | callers | _chainOrCall lib/command.js:1493 | 1375, 1527, 1547, 1615, 1619 | right |
| q2 | callers | _findCommand 1661 | 8 of 9; not 2279 `this.parent?._findCommand(alias)` | right (`this.parent = null` has no type) |
| q3 | callers | incrementNodeInspectorPort 2719 | 1284, 1298 | right |
| q4 | callers | _optionEx 732 | 780, 797 | right |
| q5 | callers | _getHelpCommand 464 | 415, 1574, 1575, 1885, 1886, help.js:43, a test call | right |
| q6 | callees | _dispatchSubcommand 1364 | _findCommand, help, _chainOrCallSubCommandHook, _chainOrCall, the arrow callback | WRONG, **T30** (new): misses `subCommand._prepareForParse()` (1368); `_findCommand` is documented `@return {Command \| undefined}` |
| q7 | sources | parsedValue at 1453 | 1443 | WRONG, T7 (known): misses 1446, assigned inside `if` |
| q8 | def | `this._exit(...)` at 1969 | 534 | right |
| q9 | callers | _callParseArg 600 | 693, 1446 | right |
| q10 | def | fn at 1497 | the parameter 1493 | right |

Entry points: the 3 exported factory arrows in index.js. Right.
