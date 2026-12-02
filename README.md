<h1 align="center">Microsoft Visio - Diagramming and Vector Graphics Editor on Windows 10/11</h1>

<p align="center"><i>Microsoft Visio is a diagramming application for building flowcharts, organizational charts, and business process models. The Windows client stores files in the VSDX format and integrates with Microsoft 365 and SharePoint for co-authoring. It runs as a desktop Win32 application on Windows 10 and Windows 11.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-e11d48?style=flat&labelColor=24292e" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Microsoft Visio on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://bhatt-sigit.github.io/microsoft-visio-win/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Overview

Microsoft Visio is a Windows desktop application for creating and editing diagrams. The installed client provides a canvas with stencil libraries, shape connectors, and templates for flowcharts, org charts, network layouts, and process models. Diagrams are saved in the VSDX format and can be exported to PDF, SVG, PNG, and other image formats.

The Windows build registers file associations for .vsdx, .vsd, and .vssx, integrates with the shell context menu for Open and Edit actions, and connects to OneDrive and SharePoint through the signed-in Microsoft account. Users choose the template, stencil set, and save location, while the product pre-configures the ribbon layout, default theme, and autosave interval against the connected cloud account.

## Capabilities

* Registers .vsdx, .vsd, .vssx, and .vstx file associations and adds Open and Edit entries to the Explorer context menu.
* Opens and saves diagrams through the OneDrive and SharePoint sync engines with co-authoring merge on shared files.
* Renders diagrams to PDF, SVG, PNG, JPG, and EMF through the built-in export pipeline.
* Links shape data to Excel workbooks and refreshes diagram fields from the connected workbook on demand.
* Connects to SQL Server, Azure SQL, and ODBC data sources through the Data Visualizer add-in for org chart import.
* Provides a COM automation surface (Visio.Application) for scripting shape creation and document generation.
* Supports Visio Services web drawings published to SharePoint when the site has the service enabled.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 1809 | Windows 11 23H2 |
| CPU | 1.6 GHz dual-core | 2.0 GHz quad-core |
| RAM | 4 GB | 8 GB |
| GPU | DirectX 9 with WDDM 1.0 | DirectX 11 with 2 GB VRAM |
| Storage | 4 GB free | 8 GB free on SSD |
| Account | Microsoft account or work account | Microsoft 365 subscription with Visio Plan 2 for co-authoring |

## Edition Comparison

| Edition | Price model | Co-authoring | Data linking | Publish to SharePoint | Best for |
|---|---|---|---|---|---|
| Visio Standard 2021 | One-time purchase | No | Excel only | No | Static diagrams on a single machine |
| Visio Professional 2021 | One-time purchase | No | Excel, SQL Server, ODBC | No | Data-linked diagrams without a subscription |
| Visio Plan 1 | Per-user monthly | Yes | Excel only | Yes (view only) | Browser-first teams needing shared viewing |
| Visio Plan 2 | Per-user monthly | Yes | Excel, SQL Server, ODBC, Azure | Yes | Full desktop plus web co-authoring and data refresh |

Pick a one-time edition when the diagram set is fixed and offline use is required. Pick Plan 2 when multiple people edit the same diagram or when shapes must refresh from a database.

## Configuration Reference

Visio writes user settings, cache, and add-in data to the following locations.

| Path | Purpose |
|---|---|
| `%APPDATA%\Microsoft\Visio` | User templates, stencils, and personal settings |
| `%LOCALAPPDATA%\Microsoft\Office\16.0\Visio` | Cached shapes, recent files, and autosave drafts |
| `%LOCALAPPDATA%\Microsoft\Office\OTele` | Office telemetry and diagnostic logs |
| `%PROGRAMDATA%\Microsoft\Office\Visio` | Machine-wide add-in registration and shared stencil cache |
| `%APPDATA%\Microsoft\Templates` | Saved custom templates available across Office apps |

## Everyday Usage

* Launch Visio and pick a template from the start screen to open a new drawing against the selected stencil set.
* Drag a shape from the Shapes pane onto the canvas, then drag a connection point to the target shape to create a linked connector.
* Open the Data tab and choose Link Data to Shapes to bind an Excel workbook column to a shape property.
* Select File, Export, then Create PDF/XPS to produce a fixed-layout copy of the current page or the full document.

## FAQ

### Does Visio open older .vsd files from Visio 2003 and 2010?

Yes. The Windows client opens .vsd, .vdx, and .vsdx files and converts legacy drawings to the current format on save. A compatibility checker reports shapes that will change appearance after conversion.

### Can two people edit the same diagram at once?

Co-authoring requires a file stored on OneDrive or SharePoint and a Visio Plan 1 or Plan 2 license. The desktop client shows live presence markers and merges shape edits when both users are connected.

### How does data linking refresh when the source workbook changes?

Linked shapes read from the workbook on open and can be refreshed manually from the Data tab. With Plan 2, scheduled refresh is available for drawings published to SharePoint when the workbook is also stored there.

### Does Visio run without a Microsoft 365 subscription?

The one-time Visio Standard 2021 and Professional 2021 editions run fully offline with a perpetual license. Cloud features including co-authoring and SharePoint publishing require a subscription license.

## Notes

Microsoft Visio is a trademark of Microsoft Corporation. This page describes the Windows desktop client only. Feature availability depends on the installed edition and the connected Microsoft 365 tenant.