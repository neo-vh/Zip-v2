# Zip-v2
a rewritten improved version of zip the code editor


## Important Shortcuts

- Ctrl + Shift + R
	- refresh your config file so the modified visuals and folder structure appear

- Ctrl + D
	- Open or close the directory view

- Ctrl + T
	- Open or close the terminal

- Ctrl + S
	- Save the currently open file

***

## How to customise the editor

```
{
  "open_folders": ["src"],
  "theme": "dark",
  "text_colour": "#D8DEE9",
  "panel_colour": "#202636",
  "editor_bg": "#181C26",
  "terminal_bg": "#181C26",
  "default_open_tab": "terminal",
  "component_render_order": ["menu_bar", "bottom" ,"directory", "loaded","editor"],
  "ignored_folders": [],
  "folder_colours": {},
  "file_colours": {},
  "directory_backgrounds": true,
  "directory_background_colour": "#2A3344"
}
```

> [!IMPORTANT]
> These are the currently available fields and what they do:
>
> - `open_folders`
>   - this specifies which folders (by name) should be opened (expanded) by default this is automatically on for the root folder
> - `theme`
>   - pretty obvious you can switch between light and dark it will change fields that arent specified to that themes options
> - `text_colour`
>   - all text that doesnt have other colour specifications use this it is also a default if custom colouring fails
> - `panel_colour`
>   - the colour the panels use aka the background of the editor outside of components like buttons
> - `editor_bg`
>   - the text edits background colour (the area in the middle of the screen duh)
> - `terminal_bg`
>   - the background of the text edits in ther terminal area this applies to warnings terminal and output
> - `default_open_tab`
>   - which tab is open by default in the terminal
> - `component_render_order`
>   - the order in which the panels render this changes how some of the are spaced for example
>     - if directory view is below loaded loaded consumes the area above directory if its below it will cut itself off to the right of directory
> - `ignored_folders`
>   - basically a git ignore these folders will not be loaded shown or scanned
> - `folder_colours`
>   - give specific names custom colous for example
>     - src for source code can be made green
> - `file_colours`
>   - same as folder colours (remember to include the extension this may change)
> - `directory_backgrounds`
>   - should the folders in the directory view have backgrounds or just be text on the panel background
> - `directory_background_colour`
>   - what colour should that background be this will do nothing if the above field is false

***

## Being implemented

- Syntax Highlighting
  - this takes a suprising amount of effort
  
- inline and regular suggestions
  - this is obviously extremely difficult 
