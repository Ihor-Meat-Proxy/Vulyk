
# UpdateJobPublic


## Properties

Name | Type
------------ | -------------
`created_at` | Date
`finished_at` | Date
`id` | string
`log_text` | string
`message` | string
`progress` | number
`status` | string
`target_version` | string
`updated_at` | Date

## Example

```typescript
import type { UpdateJobPublic } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "created_at": null,
  "finished_at": null,
  "id": null,
  "log_text": null,
  "message": null,
  "progress": null,
  "status": null,
  "target_version": null,
  "updated_at": null,
} satisfies UpdateJobPublic

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as UpdateJobPublic
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


