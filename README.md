<h1 align="center">Vectorworks Architect - BIM Design and Documentation Software on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-dc2626?style=flat" alt="Version 2026"></p>

<p align="center"><i>Vectorworks Architect - BIM modeling, construction drawings, architectural design, Windows CAD</i></p>

<p align="center"><img src="./assets/cover.png" alt="Vectorworks Architect on Windows, reference page banner" width="100%"></p>

<h2 align="center">🖱️ Windows Setup Button</h2>

<p align="center">
  <a href="https://clarkthomas55.github.io/vectorworks-architect/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Vectorworks Architect

Vectorworks Architect is a BIM application from Vectorworks, Inc. for architectural design and documentation. It combines 2D drafting, 3D modeling, and building information modeling in a single file, letting architects produce construction drawings directly from the model.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Intel Core i5 or AMD equivalent | Intel Core i7 / AMD Ryzen 7 or higher |
| RAM | 8 GB | 16 GB or more |
| GPU | 2 GB VRAM, OpenGL 3.3 | 4 GB VRAM, dedicated graphics card |
| Storage | 20 GB free space | SSD with 40 GB free space |
| Display | 1920x1080 | 2560x1440 or higher |

## Recipes

### Recipe 1: Set up a story-based model from scratch

Create a new architectural file with stories that drive wall heights automatically.

1. Open **File > New** and choose the Architect template.
2. In the Navigation palette, open the **Stories** tab and click **New Story** for each floor level.
3. Set the elevation and default wall height for each story in the **Story Setup** dialog.
4. Draw walls with the Wall tool; assign each to its story so heights inherit from the level settings.

**Gotcha:** Walls drawn before stories exist will not pick up story heights, so set up stories first.

### Recipe 2: Generate a floor plan sheet with viewports

Place a scaled plan viewport onto a title-block sheet for issuing drawings.

1. Create a sheet layer via **View > Create Sheet Layer** and pick a title block size.
2. Use **View > Create Viewport** and select the design layer containing the plan.
3. Set the viewport scale in the Object Info palette and crop to the drawing area.
4. Add a title block object and fill in the sheet data fields.

**Gotcha:** Editing the viewport annotation does not alter the design layer, so annotate in the viewport intentionally.

### Recipe 3: Schedule walls and doors from the model

Pull a live worksheet of doors with marks, types, and sizes.
​
1. Choose **Tools > Reports > Create Report**.
2. Select the Door object criteria and the fields you want (Mark, Width, Height, Type).
3. Place the worksheet on a sheet layer and format the header row.
4. Recalculate the worksheet after model changes with **Worksheet > Recalculate**.
​
**Gotcha:** Objects outside the worksheet criteria will not appear until you update the criteria.

### Recipe 4: Build a wall style with components

Define a layered wall style so thickness and materials stay consistent.

1. Open **Tools > Resource Manager** and right-click to create a new Wall Style.
2. In the **Edit Wall Style** dialog, add wall components with thickness and material assignments.
3. Set the insertion and closure settings, then save the style.
4. Apply the style from the Wall tool's Tool bar resource list.

**Gotcha:** Changing a wall style's components updates every instance, so duplicate the style before editing a one-off.

### Recipe 5: Cut a section viewport through the building

Produce a live section drawing from the model.
​
1. Draw a section line with the **Section Viewport** tool across the plan.
2. Set the view direction and depth in the Create Section Viewport dialog.
3. Place the section on a sheet layer and set its scale.
4. Add annotation and dimensions in the viewport annotation space.

**Gotcha:** Section depth controls what is cut, so a shallow depth can hide elements you expect to see.

### Recipe 6: Export drawings to DWG for consultants

Hand off plan and section sheets in DWG format.

1. Choose **File > Export > Export DWG/DXF**.
2. Select the sheet layers or design layers to include.
3. Match the export scale and units to the consultant's standard.
4. Set the DWG version in the export options and click OK.

**Gotcha:** Sheet layer exports flatten viewports into blocks; confirm the receiving party's layer conventions first.

## FAQ

### How do I migrate an older Vectorworks file to the current version?

Open the file in the current release; Vectorworks upgrades the file format automatically. Save a copy under a new name so the original remains intact.

### Can I share a Vectorworks Architect file with someone who uses a different Vectorworks product?

Yes. Vectorworks files open across the product line, though features specific to Architect may be limited in other editions. Use **File > Export** for a neutral format if needed.

### Does Vectorworks Architect support scripting and custom tools?
​
It includes Vectorworks Scripting with VectorScript and Python, plus Marionette for visual node-based automation. Access these from the **Tools > Marionette** and **Tools > Plug-ins** menus.

### How do I keep worksheet reports in sync after editing the model?

Worksheets recalculate on command; use **Worksheet > Recalculate** or set automatic recalculation in the worksheet's document preferences to refresh counts and fields.

## Notes

Vectorworks and Vectorworks Architect are trademarks of Vectorworks, Inc. This page provides workflow guidance for Windows users and is not affiliated with or endorsed by Vectorworks, Inc.

<!-- m:e38dba93aa -->

