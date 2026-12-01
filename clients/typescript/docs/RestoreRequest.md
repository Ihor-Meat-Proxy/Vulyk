
# RestoreRequest


## Properties

Name | Type
------------ | -------------
`archive` | [ContentArchive](ContentArchive.md)
`conflict` | string
`dry_run` | boolean
`mode` | string
`new_project_key` | string
`run_id` | string
`target_project_id` | string

## Example

```typescript
import type { RestoreRequest } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "archive": null,
  "conflict": null,
  "dry_run": null,
  "mode": null,
  "new_project_key": null,
  "run_id": null,
  "target_project_id": null,
} satisfies RestoreRequest

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as RestoreRequest
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


