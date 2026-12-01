
# ProjectDocument


## Properties

Name | Type
------------ | -------------
`content` | string
`content_type` | string
`created_at` | Date
`created_by` | string
`id` | string
`name` | string
`project_id` | string
`size_bytes` | number

## Example

```typescript
import type { ProjectDocument } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "content": null,
  "content_type": null,
  "created_at": null,
  "created_by": null,
  "id": null,
  "name": null,
  "project_id": null,
  "size_bytes": null,
} satisfies ProjectDocument

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ProjectDocument
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


