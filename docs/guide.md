# How to use STL Rebuild

STL Rebuild turns an STL into a SolidCraft design you can edit: extrudes, cuts, holes, fillets and named sizes, in place of a mesh.

It is made for an STL of **one part that was exported from CAD**. It isn't meant for 3D scans, sculpted shapes or assemblies.

1. [Install the plugin](#1-install-the-plugin)
2. [Open your STL](#2-open-your-stl)
3. [Rebuild it](#3-rebuild-it)
4. [Look at the result](#4-look-at-the-result)
5. [Change a size](#5-change-a-size)
6. [Add what is missing](#6-add-what-is-missing)
7. [The form's fields](#the-forms-fields)
8. [The other commands](#the-other-commands)
9. [If something goes wrong](#if-something-goes-wrong)

The pictures show SolidCraft 0.76.0 and 0.77.0, and sample parts from this repository.

## 1. Install the plugin

Download `stl-rebuild-<version>.zip` from the [releases](https://github.com/glitchau/stl-rebuild-solidcraft/releases). Don't unzip it.

In SolidCraft, open Preferences (the gear at the top right). Choose **Plugins** (1), then **Install plugin…** (2), and pick the zip.

![The Plugins page of Preferences, with Plugins and Install plugin marked](guide/install-1-preferences.png)

SolidCraft shows what the plugin asks for. Next to **stl (read)**, press **Browse…** and pick the folder where you keep your STLs (1). Then press **Install** (2).

<img src="guide/install-2-folder.png" width="405" alt="The Install plugin window, with the folder field and the Install button marked">

### Why it asks for a folder

**The plugin asks for a folder when you install it, and again in the Rebuild STL file form, because of a current limitation in SolidCraft. A plugin can't open a file picker for a single STL: SolidCraft only lets it read files in a folder you have allowed. This is being worked on, so that you can browse straight to the STL.**

The plugin can read the folder you approve and the folders inside it. It can't write there.

**To change the folder later,** install the same zip again. The window then shows the approved folder. Pick another one and press **Replace**.

**The first session is slower,** after an install and after an update. SolidCraft makes the plugin's fast code after the first run, and uses it from its next start. For a large STL, rebuild a small one first, wait a few seconds and restart SolidCraft.

## 2. Open your STL

Choose **File › Open…** and pick the STL. This is where you browse for the file. The part appears as a mesh, with one feature in the list on the left.

![An STL of a bulkhead fitting, open in SolidCraft](guide/open-stl.png)

## 3. Rebuild it

On the **Model** tab, open the **STL Rebuild** menu (1) and choose **Rebuild STL file** (2).

![The STL Rebuild menu, with Rebuild STL file marked](guide/rebuild-1-menu.png)

The form opens at the right, here for another sample part:

<img src="guide/rebuild-2-form.png" width="284" alt="The Rebuild STL file form, with the file, the folder and the Rebuild button marked">

1. **STL file** is filled in with the STL you opened.
2. **STL folder** is empty the first time. Press **Browse…** and pick the folder the STL is in. After that, the form fills in the last folder you used. Check it when your STL is in another one.
3. Press **Rebuild**.

Most parts take less than a minute and a half. A detailed part can take 5 minutes.

> **Version 0.35.0 and older** don't fill in the form. Type the file's name with `.stl` at the end, and keep the STL in the folder you approved at install. For a file over 1 MB, pick that folder in the form too.

## 4. Look at the result

The mesh is replaced by a solid, and its features are in the list on the left. Here they are a revolve, a boss, a pocket, a chamfer and a thread.

![The rebuilt fitting, with its features in the list on the left](guide/result.png)

- **Your STL is still there,** as a hidden mesh body to compare with or measure from.
- **To take the rebuild back,** use Undo once.
- **Save the design** as you would any other. The STL file itself isn't changed.

The plugin compares the rebuild with the STL. Where they differ by more than the tolerance, it leaves a note on the part: see [Add what is missing](#6-add-what-is-missing).

## 5. Change a size

Press **Parameters** on the Model tab. The sizes a designer would change have names, such as `base_across_flats`.

![The Parameters window with the named sizes of the fitting](guide/parameters.png)

Type a new value, press Enter, then **OK**. The part follows:

![The fitting with a hexagon of 36 mm, and the same fitting with 46 mm](guide/resized.png)

You can also edit any feature or sketch in the list, as in a design you drew yourself.

## 6. Add what is missing

The plugin doesn't guess at a shape it can't recognise. It leaves the shape out and puts a note on the part. In this example, the two mounting holes were left out on purpose:

![A bearing housing with two notes that say a round hole is missing](guide/missing-features.png)

The notes are in the list on the left, under **Annotations › Missing features**. Take them one at a time:

1. **Read the note.** "Missing" says what to add and where, such as a round hole, 8 mm across and 10 mm long. "Too much material" usually means that a cut is missing.
2. **Add the feature** to the rebuilt body with SolidCraft's own tools.
3. **Check your work.** Open the **STL Rebuild** menu and choose **Check against the STL**, then press **Check**. You can leave its fields as they are. The notes of the places you closed go away, the open ones stay, and a place that got worse gets a new note. It changes none of your features.

To see whether your new sizes can be changed too, tick **Try the sizes too** in that form. To remove all the notes at any time, delete "Missing features".

> **Version 0.35.0 and older** don't have this check. Show the hidden mesh body, compare the place by eye, and delete the note yourself.

If the list holds a long row of thin extrudes, the plugin found no usable design and built the shape in slices. You can use that solid as it is, but it is hard to edit.

## The form's fields

| Field | What it does | When to change it |
|---|---|---|
| STL file | The STL to rebuild. | It is filled in from the STL you opened. |
| STL folder | The folder that file is in. | When the STL is in another folder than last time. |
| File units | The unit of the numbers in the STL. An STL doesn't say. | When the part comes out far too large or too small: inches read as mm give a part 25 times too small. |
| Tolerance | The most the rebuild may differ from the STL. | 0.05 mm suits an STL exported from CAD. |
| Body name | The name of the new body. | Leave it empty to use the file's name. |
| Ask when two designs fit equally well | Opens a question when the STL can be read in two ways. You pick the one you want. | Turn it off to always get the plugin's first choice. |

Under **Advanced**, "Keep the STL as a hidden reference mesh" is worth leaving on. The others are for special cases.

## The other commands

All of them are in the **STL Rebuild** menu.

| Command | Use it for |
|---|---|
| Rebuild open STL | A small STL that is open in SolidCraft, up to 16,384 triangles. It needs no file or folder. |
| Rebuild STL file | An STL of any size. |
| Check against the STL | A design you finished or changed by hand. It says how well the part fits the STL now. |
| Read STL only | An STL that ran out of time on a slow computer. It reads first, and then opens the form that builds. |
| Analyse STL | Seeing what the plugin finds. It changes nothing. |
| Build a design that was read | Building what "Read STL only" found. That form opens by itself. |
| Two designs fit this STL | Switching to the other design, after a rebuild that asked which one you want. |
| This STL may be in another unit | Building the part again in another unit. That form opens by itself, when the sizes look like inches, centimetres or metres. |
| STL Rebuild Help | A short description of every command, for people and AI agents. |

## If something goes wrong

| What you see | What to do |
|---|---|
| **Rebuild** is grey, with "file path has no applicable folder grant" | The folder that was filled in isn't the one you approved. Pick it again with **Browse…**, or [approve it](#why-it-asks-for-a-folder) so that you don't have to each time. |
| "this STL is over 1 MB" | The form has no folder. Press **Browse…** and pick the folder the STL is in. |
| "permission denied: command file.insert_mesh" | The STL is outside the approved folder, in version 0.35.0 or older. Move the STL into that folder, or update the plugin. |
| Rebuild open STL refuses the mesh as too fine | It has more than 16,384 triangles. Use **Rebuild STL file**. |
| "this design has no STL mesh to rebuild" | Open the STL first, with **File › Open…**. |
| A form asks which unit the STL is in | The sizes look like another unit's, such as inches. **Apply** builds the part again in that unit. **Cancel** keeps it in millimetres. |
| The part is far too large or too small | Undo, then choose the right **File units**. |
| The run ends before the design is finished | Use **Read STL only**. Its form usually opens by itself. |

Still stuck? [Open an issue](https://github.com/glitchau/stl-rebuild-solidcraft/issues) with the message and the plugin's version. Issues are public, so attach your STL only if you are happy to share it.
