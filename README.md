# ProjectCraft 📊

A native desktop Microsoft Project (`WINPROJ.EXE`) companion application and project management suite written in Rust with `eframe` and `egui`.

Built with clean-room reverse engineering of Microsoft Project scheduling algorithms and OLE2 file formats, ProjectCraft provides real-time CPM (Critical Path Method) scheduling, interactive Gantt charts, network PERT diagrams, milestone tracking, and seamless cross-platform interoperability.

---

## 🌟 Key Features

- **OLE2 Microsoft Project (`.MPP`) Support**: Authentic compound document generation and reading (`/TBkndTask/FixedMeta`, `FixedData`, `VarMeta`, `Var1Data`) alongside embedded snapshot streams.
- **Open-Source PM System Interoperability**:
  - **Microsoft Project / OpenProject XML (`.xml`)**: Industry standard XML project schema export.
  - **Web Gantt JSON (`.json`)**: Direct compatibility with Frappe Gantt, DHTMLX Gantt, and Mermaid Gantt.
  - **Spreadsheet CSV (`.csv`)**: Full tabular export for Excel and LibreOffice.
  - **Executive Markdown (`.md`)**: Comprehensive project status reports with milestone tables and progress breakdown.
  - **GitHub Issues Sync (`GITHUB_ISSUES.md`)**: Convert project tasks and milestones directly into GitHub Issues format.
- **High-Performance CPM Engine**:
  - Forward pass (Early Start, Early Finish).
  - Backward pass (Late Start, Late Finish).
  - Total Slack / Float calculation.
  - Zero-float critical path identification.
  - 4 standard dependency types:
    - **FS** (Finish-to-Start)
    - **SS** (Start-to-Start)
    - **FF** (Finish-to-Finish)
    - **SF** (Start-to-Finish) with lag days.
  - Automatic milestone detection (zero-duration tasks).
  - Summary task rollup (hierarchical duration, start/finish, and progress).
- **Multiple Rich Views**:
  - **Gantt Chart**: Canvas view with customizable zoom (10px–80px/day), weekend shading, milestone diamond markers, summary brackets, progress overlay, and crimson critical path highlight.
  - **Network Diagram (PERT)**: 3-tier node cards displaying ES, EF, LS, LF, Float, Duration, and Task Name organized in topological rank columns.
  - **Timeline Roadmap**: Executive panoramic timeline showing phase banners and milestone callout pins.
  - **Task Sheet**: Full interactive spreadsheet with add, delete, indent, outdent, reorder, and live WBS calculation.
  - **Resource Pool**: Manage human, material, and cost resources with rates and allocations.
  - **Calendar Settings**: Configure weekly working days, daily shift hours, and holiday exceptions.
- **Themes**: Instant toggle between Dark Mode and Light Mode.
- **Automated Screenshot & CI Support**:
  - Headless `--screenshot <output.png>` CLI argument running 120 settling frames without requiring user focus.
  - GitHub Actions CI workflow included in `.github/workflows/ci.yml`.

---

## 🚀 Quick Start

### Prerequisites
- [Rust & Cargo](https://rustup.rs/) (1.75 or later)

### Build and Run

```bash
# Clone the repository
git clone https://github.com/<your-username>/<your-repo-name>.git
cd <your-repo-name>

# Launch the desktop application
cargo run

# Or run the optimized release build
cargo run --release
```

### 📂 Loading Existing Projects & Authentic Microsoft Project (.MPP) Files

ProjectCraft includes an interactive **Project File Chooser & Search** engine with automatic multi-directory scanning:

1. **Automatic Directory Scanning**:
   - ProjectCraft automatically discovers all `.mpp`, `.xml`, `.json`, and `.csv` project files in the current folder, `app/`, and parent directories.
2. **Interactive Search & File Chooser**:
   - Go to **📁 File & GitHub** (or click the **📂 Open Project...** button in the top navigation ribbon).
   - Use the live search bar to filter by filename (e.g. typing `ProjectManagementPlan`).
   - Click **📂 Open Project** on any discovered file row to immediately open it in 1 click!
3. **Smart Path Resolution**:
   - If typing a path into the manual File Path bar, ProjectCraft checks the current folder, `app/`, `../app/`, and parent folders, automatically resolving relative paths.
4. **Command-Line Direct Loading**:
   ```bash
   # Open an MPP project directly on startup
   cargo run --release -- ProjectManagementPlan.mpp

   # Or open and take a headless verification screenshot
   cargo run --release -- ProjectManagementPlan.mpp --screenshot mpp_view.png
   ```

### 📄 Opening Projects in Microsoft Project
Microsoft Project validates undocumented proprietary binary headers on raw `.MPP` files (displaying *"Project cannot open the file. Check that the file format is recognized by Project"* on third-party files). To open your schedule seamlessly in Microsoft Project:
1. In ProjectCraft, switch to **File & GitHub** and click **MS Project XML (.XML)**.
2. Click **Export XML (Microsoft Project)** to save `project.xml`.
3. In Microsoft Project, navigate to **File > Open > Browse**, select **XML Format (*.xml)**, and open `project.xml`.
4. All tasks, WBS codes, start/finish dates, dependencies, milestones, and resources will load natively with 100% fidelity.

### Automated Headless Screenshot Test
```bash
cargo run --release -- --screenshot preview.png
```

---

## 📂 Pushing this Build to Your GitHub Repository

To save this project to your GitHub account:

1. **Create an empty repository on GitHub**:
   - Go to [GitHub New Repository](https://github.com/new).
   - Enter your repository name (e.g. `projectcraft` or `my-project-manager`).
   - Do **not** initialize with README or `.gitignore` (they are already included here).

2. **Run Git commands in this folder**:
   ```bash
   git init
   git add .
   git commit -m "Initial commit of ProjectCraft desktop application"
   git branch -M main
   git remote add origin https://github.com/<your-username>/<your-repo-name>.git
   git push -u origin main
   ```

3. **Or run the included helper scripts**:
   - On Windows: Run `save_to_github.bat`
   - On macOS/Linux: Run `bash save_to_github.sh`

---

## 📜 Reverse Engineering & Clean Room Documentation
- Detailed mathematical algorithms and decompiled function cross-references are documented in [`MECHANICS.md`](MECHANICS.md).
- Normalized parameter constants are stored in [`mechanics.json`](mechanics.json).
