
# ExecutionsTreeNode


## Properties

Name | Type
------------ | -------------
`children` | Array&lt;object&gt;
`display_id` | string
`id` | string
`kind` | string
`mode` | string
`name` | string
`parent_id` | string
`reference` | string
`status` | string

## Example

```typescript
import type { ExecutionsTreeNode } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "children": null,
  "display_id": null,
  "id": null,
  "kind": null,
  "mode": null,
  "name": null,
  "parent_id": null,
  "reference": null,
  "status": null,
} satisfies ExecutionsTreeNode

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ExecutionsTreeNode
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


