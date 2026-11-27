# ``plcsv``

Simple CLI to transform an XML file following the [Microsoft Project XML schema](https://learn.microsoft.com/en-us/office-project/xml-data-interchange/xml-schema-for-the-project-element?view=project-client-2016) to a comma-separated CSV.

The main usage of this CLI is to obtain CSV files you can import in Navisworks of ProjectLibre plans (hence the ``pl`` in the name): ProjectLibre can export a project in XML format following said schema, but that cannot be directly read by Navisworks. Manual creation of a CSV file following Naviswork's requirements (using `,`as the delimiter, as well as an encoding Navisworks can understand (in this case, that is ``UTF-8-BOM``)) is possible, but tedious, especially for larger project files. Hence, this CLI is a thing.

## Usage
Either compile from source using ``cargo`` or download the latest executable from the releases page and put it somewhere in your PATH. Due to the fact that Navisworks only runs on Windows, only Windows executables are available for the time being (but you can compile *nix ones from source, there are no OS-specific components. However, in non-Windows OSes, the CSV exported will be regular ``UTF-8`` without the BOM).

Running ``plcsv parse <input file>.xml`` will create a file with the same name as the original, in the same directory. In order to specifcy the name of the output **file**, use the ``-o`` argument. The software, by default, does not overwrite existing CSV files, pass the ``--force`` or ``-f`` argument if you want it to do so. 

Due to the main reason of existence of this program being importing it to a BIM4D  coordination software, not all information from the XML file is included. The only fields that are included are the tasks, and from them their following fields:
- the task ID
- the task name
- the task beginning date
- the task ending date
- any extra/user added field
