
# LlmContextPreviewItem


## Properties

Name | Type
------------ | -------------
`approx_tokens` | number
`id` | string
`kind` | [LlmContextItemKind](LlmContextItemKind.md)
`path` | string
`selected` | boolean
`title` | string
`truncated` | boolean

## Example

```typescript
import type { LlmContextPreviewItem } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "approx_tokens": null,
  "id": null,
  "kind": null,
  "path": null,
  "selected": null,
  "title": null,
  "truncated": null,
} satisfies LlmContextPreviewItem

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as LlmContextPreviewItem
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


