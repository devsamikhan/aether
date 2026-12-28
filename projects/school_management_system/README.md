# AETHER School Management System (CLI)

A complete, persistent, command-line **School Management System** written in pure **AETHER** with **WAL-backed Database persistence** and **Lean 4 mathematically verified core rules**.

## Modules Included
1. **Students Management** — Add, list, search (ID/name/class), update, delete (cascading), and full student profile view.
2. **Teachers Management** — Add, list, and remove teachers with subjects & salaries.
3. **Courses & Enrollment** — Create courses, track live seat availability (`safe_available_seats`), enroll students, and view class rosters.
4. **Attendance Management** — Single student marking, bulk marking for the whole school, and full attendance percentage report.
5. **Exams, Grades & Report Cards** — Record 3-subject marks (`calc_total_marks_3` + `classify_grade_code`), print report cards, and view ranked toppers leaderboard.
6. **Fee Management & Finance** — Generate fee vouchers with scholarship/discount (`calc_net_tuition`) and capped late fines (`calc_late_fee_total`), accept verified partial/full payments (`calc_remaining_fee`), and list defaulters.
7. **Notice Board** — View and post school announcements.
8. **Dashboard & Analytics** — Live KPIs for students, teachers, courses, attendance rate, exam average/pass rate, and fee revenue.
9. **JSON Backup Export** — Export the entire school database to a formatted JSON backup file (`File.write` + `Json.pretty`).
10. **Lean 4 Proof Status** — Inspect Lean 4 kernel approval, stripped `ensure` checks, bytecode savings, and SHA-256 certificate.

## How to Run

```powershell
# Standard run
aether run projects/school_management_system/school_cli.ae

# Strict Lean 4 Mathematical Proof Gate + Proof-Guided Optimization
aether run --verified projects/school_management_system/school_cli.ae

# Verify all 6 school intent contracts with Lean 4 kernel
aether verify projects/school_management_system/school_cli.ae --lean

# Build a standalone proof-carrying executable
aether build projects/school_management_system/school_cli.ae --verified --lean --standalone -o school_sms.exe
```

On first run, `school_data.db` is automatically created with realistic sample data (teachers, courses, students, enrollments, attendance, exams, fee vouchers, and notices) so you can explore every module immediately.
