
# PageRunItemViewItemsInner


## Properties

Name | Type
------------ | -------------
`case_key` | string
`case_priority` | string
`case_title` | string
`item` | [RunItem](RunItem.md)

## Example

```typescript
import type { PageRunItemViewItemsInner } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "case_key": null,
  "case_priority": null,
  "case_title": null,
  "item": null,
} satisfies PageRunItemViewItemsInner

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as PageRunItemViewItemsInner
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


