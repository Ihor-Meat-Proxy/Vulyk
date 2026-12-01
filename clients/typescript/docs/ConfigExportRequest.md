
# ConfigExportRequest


## Properties

Name | Type
------------ | -------------
`format` | string
`include_data` | boolean
`include_folder_structure` | boolean
`include_memberships` | boolean
`project_ids` | Array&lt;string&gt;
`project_keys` | Array&lt;string&gt;
`project_scope` | string
`secrets_passphrase` | string

## Example

```typescript
import type { ConfigExportRequest } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "format": null,
  "include_data": null,
  "include_folder_structure": null,
  "include_memberships": null,
  "project_ids": null,
  "project_keys": null,
  "project_scope": null,
  "secrets_passphrase": null,
} satisfies ConfigExportRequest

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ConfigExportRequest
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


