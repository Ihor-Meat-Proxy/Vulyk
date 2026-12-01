
# ChatPlacement


## Properties

Name | Type
------------ | -------------
`folder_id` | string
`folder_path` | string
`new_folder_name` | string
`project_id` | string
`reason` | string

## Example

```typescript
import type { ChatPlacement } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "folder_id": null,
  "folder_path": null,
  "new_folder_name": null,
  "project_id": null,
  "reason": null,
} satisfies ChatPlacement

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ChatPlacement
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


