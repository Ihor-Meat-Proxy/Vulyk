
# AttachmentMeta


## Properties

Name | Type
------------ | -------------
`content_type` | string
`created_at` | Date
`entity_id` | string
`entity_type` | string
`filename` | string
`id` | string
`project_id` | string
`size_bytes` | number

## Example

```typescript
import type { AttachmentMeta } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "content_type": null,
  "created_at": null,
  "entity_id": null,
  "entity_type": null,
  "filename": null,
  "id": null,
  "project_id": null,
  "size_bytes": null,
} satisfies AttachmentMeta

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as AttachmentMeta
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


