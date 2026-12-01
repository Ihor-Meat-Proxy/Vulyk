
# ManualBackupRequest


## Properties

Name | Type
------------ | -------------
`destination_id` | string
`include_attachments` | boolean
`pack_mode` | string
`project_id` | string

## Example

```typescript
import type { ManualBackupRequest } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "destination_id": null,
  "include_attachments": null,
  "pack_mode": null,
  "project_id": null,
} satisfies ManualBackupRequest

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ManualBackupRequest
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


