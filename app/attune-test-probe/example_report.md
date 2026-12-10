# Auto-test report (sample app with a planted bug, not Attune)

**FAILED**: 10 of 11 steps passed.

| # | Step | Result | Screenshot | Note |
|---|---|---|---|---|
| 1 | open Budgets | ✅ pass | step01_open_budgets.png | tapped “Budgets” |
| 2 | tap Add | ✅ pass | step02_tap_add.png | tapped “Add” |
| 3 | type 250 | ✅ pass | step03_type_250.png | typed “250” |
| 4 | tap Save | ✅ pass | step04_tap_save.png | tapped “Save” |
| 5 | check the total says 1,250 | ❌ fail | step05_check_the_total_says_1_250.png | the screen says “Total: 1,025 EGP” |
| 6 | go back | ✅ pass | step06_go_back.png |  |
| 7 | open Tasks | ✅ pass | step07_open_tasks.png | tapped “Tasks” |
| 8 | tap Add task | ✅ pass | step08_tap_add_task.png | tapped “Add task” |
| 9 | type Buy safety shoes | ✅ pass | step09_type_buy_safety_shoes.png | typed “Buy safety shoes” |
| 10 | tap Save | ✅ pass | step10_tap_save.png | tapped “Save” |
| 11 | check the screen shows Buy safety shoes | ✅ pass | step11_check_the_screen_shows_buy_safety_shoes.png |  |

## Where it differed
- Step 5 “check the total says 1,250”: expected **1,250**, the screen said **Total: 1,025 EGP**.
