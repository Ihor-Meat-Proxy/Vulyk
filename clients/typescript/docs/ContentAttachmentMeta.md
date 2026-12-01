
# ContentAttachmentMeta


## Properties

Name | Type
------------ | -------------
`content_type` | string
`entity_key` | string
`entity_type` | string
`filename` | string
`id` | string
`size_bytes` | number

## Example

```typescript
import type { ContentAttachmentMeta } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "content_type": null,
  "entity_key": null,
  "entity_type": null,
  "filename": null,
  "id": null,
  "size_bytes": null,
} satisfies ContentAttachmentMeta

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ContentAttachmentMeta
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


