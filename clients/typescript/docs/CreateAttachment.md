
# CreateAttachment


## Properties

Name | Type
------------ | -------------
`content_base64` | string
`content_type` | string
`entity_id` | string
`entity_type` | string
`filename` | string

## Example

```typescript
import type { CreateAttachment } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "content_base64": null,
  "content_type": null,
  "entity_id": null,
  "entity_type": null,
  "filename": null,
} satisfies CreateAttachment

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CreateAttachment
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


