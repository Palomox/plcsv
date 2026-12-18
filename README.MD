# ``plcsv``

Simple CLI to transform an XML file following the [Microsoft Project XML schema](https://learn.microsoft.com/en-us/office-project/xml-data-interchange/xml-schema-for-the-project-element?view=project-client-2016) to a comma-separated CSV.

The main usage of this CLI is to obtain CSV files you can import in Navisworks of ProjectLibre plans (hence the ``pl`` in the name): ProjectLibre can export a project in XML format following said schema, but that cannot be directly read by Navisworks. Manual creation of a CSV file following Naviswork's requirements (using `,`as the delimiter, as well as an encoding Navisworks can understand (in this case, that is ``UTF-8-BOM``)) is possible, but tedious, especially for larger project files. Hence, this CLI is a thing.

## Installation

### Pre-compiled binaries
You can download pre-compiled binaries for Windows from the Releases page. Due to the fact that most BIM software only runs on Windows, only Windows executables are available for the time being (but you can compile *nix ones from source, there are no OS-specific components. However, in non-Windows OSes, the CSV exported will be regular ``UTF-8`` without the BOM).
#### Installer
There is a Windows installer available on every release (`plcsv-x.x.x-setup.exe`), which you can download and run and will perform all setup necessary for you to be able to use `plcsv` with no additional manual setup

As the installer is not signed, you will receive a Windows SmartScreen warning when you run it: this is due to the fact that Windows Defender has no reputation record on the executable, not because of it being unsafe.
#### Standalone CLI
You may also download just the `plcsv.exe` of the CLI which you must manually place somewhere within your `PATH`.  

### Installing with ``cargo``
You may also install the program is using cargo:
```bash
cargo install --git https://github.com/Palomox/plcsv
```

### Compiling from source
You can also compile ``plcsv`` from source using ``cargo``:
```bash
cargo build --profile release 
```
## Usage
Running ``plcsv parse <input file>.xml`` will create a file with the same name as the original, in the same directory. In order to specifcy the name of the output **file**, use the ``-o`` argument. The software, by default, does not overwrite existing CSV files, pass the ``--force`` or ``-f`` argument if you want it to do so. 

Due to the main reason of existence of this program being importing it to a BIM4D  coordination software, not all information from the XML file is included. The only fields that are included are the tasks, and from them their following fields:
- the task ID
- the task name
- the task beginning date
- the task ending date
- any extra/user added field
