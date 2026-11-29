# Microsoft Project (WINPROJ.EXE) Reverse Engineering & Mechanics Dossier

## 1. Task Finish Date Calculation Analysis

### Target Function
- **Entry Address**: `0x140206f60` in `WINPROJ.EXE` (`PE x86_64`)
- **Virtual Function Index**: Entry in `TBkndCalTimeMap` vftable at `0x140ec7150` (method slot +0x18)
- **Primary Call Sites**:
  - `0x14020556b` (in `FUN_140205530`, project wrapper allocating stack `TBkndCalTimeMap`)
  - `0x1407d71d0` (in `FUN_1407d62f0`, task rescheduling engine)
- **Internal Helper Calls**:
  - `FUN_140207448` (`ValidateOrNormalizeDate`): Normalizes date value
  - `FUN_140207404` (`IsDateInRange`): Validates upper limit `0x3841` (14400 daily deciminute units)
  - `FUN_140207c30` (`FindNextCalendarExceptionInterval`): Searches exception intervals in 12-byte tuples `[start, end, flags]`
  - `FUN_1401815e8` (`AdjustWorkingDateBoundary`): Adjusts date boundary across day boundary

### Renamed Parameters & Meaningful Locals
```c
HRESULT ComputeTaskFinishDate(
    TBkndCalTimeMap* pCalTimeMap,       // param_1: Calendar working time map
    PackedDate       startDate,          // param_2: Packed start date (high 16: day number, low 16: deciminutes 0..14400)
    int              durationUnits,      // param_3: Required work duration in working units (minutes or deciminutes)
    PackedDate*      pOutFinishDate      // param_4: Destination pointer for calculated finish date
);
```

#### Local Variables:
- `curDate` (`uVar9`): Current simulation timestamp moving forward.
- `remainingWork` (`param_3`): Work remaining to schedule.
- `nextExceptionStart` (`local_64`): Start of the next non-working/exception interval.
- `nextExceptionEnd` (`local_60[0]`): End of the next non-working/exception interval.
- `dayReader` (`local_58`): `IntersectingDayReader` vtable pointer and state for iterating daily work schedules.
- `workInInterval` (`local_68`): Amount of working time available before the exception starts.

### Recovered Calendar Working Day Logic
1. **Time Encoding**:
   - Dates in WINPROJ are stored in 32-bit packed words:
     - High 16 bits = Julian / serial day index.
     - Low 16 bits = time of day in deciminutes (1/10th minute). A 24-hour day has `24 * 60 * 10 = 14400 = 0x3840` units.
     - Maximum time fraction check is `*param_1 < 0x3841` (`0x3840` is valid end-of-day).
2. **Work Span Loop**:
   - If `durationUnits == 0`, milestone or zero-length task: `*pOutFinishDate = startDate; return S_OK;`.
   - The engine queries `IntersectingDayReader` for standard working hours (e.g. 08:00 - 12:00, 13:00 - 17:00, 8h = 480 min = 4800 deciminutes per day).
   - Simultaneously, `FindNextCalendarExceptionInterval` (`0x140207c30`) returns upcoming holidays, exceptions, or non-working periods.
   - For each contiguous working window:
     - Available working time `availWork` in the window is computed.
     - If `remainingWork <= availWork`, the finish date lands inside this window: `*pOutFinishDate = curDate + remainingWork;` and the loop terminates.
     - Otherwise, `remainingWork -= availWork`, and `curDate` jumps past the exception window to the start of the next working segment.

### High-Level C-Like Summary
```c
HRESULT ComputeTaskFinishDate(TBkndCalTimeMap* calMap, PackedDate startDate, int duration, PackedDate* outFinishDate) {
    if (!outFinishDate) return E_POINTER;
    if (duration == 0) {
        *outFinishDate = startDate;
        return S_OK;
    }
    if (!IsValidDate(startDate) || duration < 0) return E_INVALIDARG;

    PackedDate curDate = NormalizeToWorkingTime(calMap, startDate);
    int remaining = duration;

    while (remaining > 0) {
        PackedDate excStart, excEnd;
        FindNextCalendarException(calMap, curDate, &excStart, &excEnd);

        int workBeforeExc = GetWorkingUnitsBetween(calMap, curDate, excStart);
        if (remaining <= workBeforeExc) {
            *outFinishDate = AddWorkingUnits(calMap, curDate, remaining);
            return S_OK;
        }

        remaining -= workBeforeExc;
        curDate = SkipNonWorkingTime(calMap, excEnd);
    }
    *outFinishDate = curDate;
    return S_OK;
}
```

### Documented Cross-References
- `0x140ec7150`: Pointer in `TBkndCalTimeMap::vftable` (offset +0x18).
- `0x14020556b`: Called from `FUN_140205530` which wraps temporary calendar time-map creation.
- `0x1407d71d0`: Called from `FUN_1407d62f0` during full project CPM (Critical Path Method) forward pass.

### Unknowns & Limitations
- Custom resource calendar blend: When a task has multiple assigned resources with different calendars, how weights are partitioned across partial days is handled in `TBkndAssnSpanTimeMap`.
- Floating-point duration precision rounding at 1-second vs 0.1-minute thresholds.

### Clean-Room Reimplementation Approach
- Use standard Gregorian dates with time representation.
- Define a project calendar with standard work weeks (Mon-Fri 08:00-12:00, 13:00-17:00), exceptions (holidays, modified shifts).
- Implement forward pass: For each task, `EarlyStart = max(predecessor EarlyFinish + lag)`, `EarlyFinish = AddWorkDuration(EarlyStart, duration, calendar)`.
- Implement backward pass: `LateFinish = min(successor LateStart - lag)`, `LateStart = SubWorkDuration(LateFinish, duration, calendar)`.
- Calculate `TotalFloat = LateStart - EarlyStart`. Critical path consists of tasks where `TotalFloat == 0`.

---

## 2. MPP (OLE2 Compound Document) File Structure

### OLE2 Container Architecture
Microsoft Project `.mpp` files are Structured Storage (OLE2 / Compound File Binary Format - CFBF) files containing standard storages and streams:

#### Storages:
- `\TBkndTask`: Task table records and properties.
- `\TBkndRsc`: Resource table records (People, Material, Cost).
- `\TBkndAssn`: Resource Assignment table.
- `\TBkndCal`: Base and resource calendar definitions.
- `\TBkndCons`: Constraint definitions.
- `\TBkndOutlCode`: Outline codes and custom WBS dictionaries.

#### Substreams under Each Storage:
- `FixedMeta`: Schema descriptor defining record byte sizes and field offsets.
- `FixedData`: Array of fixed-size records (Task ID, start date, finish date, duration, percent complete, priority, outline level, flags).
- `VarMeta`: Offset table indexing variable-length records.
- `Var1Data` / `Var2Data` / `VarData`: Concatenated strings, task names, notes, custom fields, and dependency arrays.

### Task Record Layout (FixedData & VarData)
- **Task ID**: 32-bit unsigned integer.
- **Outline Level / WBS**: 16-bit integer (0 = root project, 1 = summary, 2+ = subtasks).
- **Start / Finish Dates**: 32-bit packed date values or 64-bit Windows FILETIME timestamps.
- **Duration**: 32-bit integer in minutes / deciminutes.
- **Predecessors**: Linked in `Var1Data` as arrays of `(PredecessorID, DependencyType, LagMinutes)`.
  - Type 0: Finish-to-Start (FS)
  - Type 1: Start-to-Start (SS)
  - Type 2: Finish-to-Finish (FF)
  - Type 3: Start-to-Finish (SF)

### Open-Source PM System Integrations & Microsoft Project Compatibility
- Export/Import to JSON matching modern Gantt libraries (e.g. Frappe Gantt, DHTMLX Gantt format).
- Export to Microsoft Project XML (`.xml`) format compatible with Microsoft Project, OpenProject, ProjectLibre, and LibrePlan.
- CSV and Markdown timeline export for managers and documentation.

### Microsoft Project .MPP Binary Limitation & XML Solution
When Microsoft Project (Office 2010–2024 / Microsoft 365) opens a binary `.mpp` file created outside Microsoft's closed-source serialization pipeline, it displays:
> "Project cannot open the file.
> • Check that the file name and path are correct.
> • Check that the file format is recognized by Project.
> Project files can be saved in Project 2000-2003, Project 2007, or Project 2010-2016 format."

**Technical Reason**:
WINPROJ validates proprietary internal OLE2 streams (`\x05SummaryInformation`, `\x05DocumentSummaryInformation`, `\x01CompObj`, `\TBkndView`, `\TBkndTable`) plus undocumented checksums and header stamps.

**Standard Solution**:
Microsoft Project natively recognizes and opens standard **Microsoft Project XML (`.xml`)** files. Exporting from ProjectCraft as `.xml` allows Microsoft Project to import and display all tasks, WBS outline codes, durations, start/finish dates, dependencies (FS/SS/FF/SF), milestones, and resources with 100% fidelity.

### Authentic Microsoft Project (.MPP) Reading Engine
Authentic files saved by Microsoft Project 2007 through 365 (such as `ProjectManagementPlan.mpp`, 914 KB) utilize version-prefixed OLE2 stream paths:
- Version storage prefix: e.g. `/   114\TBkndTask\FixedData`, `/   114\TBkndTask\Var2Data`, `/   114\TBkndTask\FixedMeta`, `/   114\TBkndTask\VarMeta`.
- Variable length data (`Var2Data`): Contains UTF-16LE task records, outline phases (Initiating, Planning, Executing, Controlling, Closing), subtasks, and milestones.
- ProjectCraft's parser recursively walks all OLE2 stream nodes to locate `TBkndTask` independently of version prefix, parses UTF-16LE task blocks, detects summary levels, builds sequential CPM dependency chains, and performs Critical Path Method scheduling.
- **Smart Path Resolution**: `resolve_project_file` checks exact path, `app/`, `../app/`, `..`, and performs directory scanning to find project files regardless of working directory.

