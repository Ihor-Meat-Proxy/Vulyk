# ImportReport


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**case_ids** | **List[UUID]** |  | 
**created_cases** | **int** |  | 
**created_suites** | **int** |  | 
**importer_id** | **str** |  | 
**skipped** | **int** |  | 
**warnings** | **List[str]** |  | 

## Example

```python
from vulyk_client.models.import_report import ImportReport

# TODO update the JSON string below
json = "{}"
# create an instance of ImportReport from a JSON string
import_report_instance = ImportReport.from_json(json)
# print the JSON string representation of the object
print(ImportReport.to_json())

# convert the object into a dict
import_report_dict = import_report_instance.to_dict()
# create an instance of ImportReport from a dict
import_report_from_dict = ImportReport.from_dict(import_report_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


