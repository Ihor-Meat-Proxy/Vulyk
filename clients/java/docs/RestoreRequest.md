

# RestoreRequest


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**archive** | [**ContentArchive**](ContentArchive.md) | Inline archive (JSON ContentArchive). For ZIP uploads use multipart endpoint. |  [optional] |
|**conflict** | **String** | skip | overwrite — used with merge |  [optional] |
|**dryRun** | **Boolean** |  |  [optional] |
|**mode** | **String** | new_project | merge | replace |  [optional] |
|**newProjectKey** | **String** | Optional new key when mode&#x3D;new_project and key would clash. |  [optional] |
|**runId** | **UUID** | When set, load archive bytes from this completed backup run. |  [optional] |
|**targetProjectId** | **UUID** | Target project for merge/replace. Ignored for new_project (uses archive key, may rename). |  [optional] |



