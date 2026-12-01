
# DatasetRowView


## Properties

Name | Type
------------ | -------------
`dataset_id` | string
`id` | string
`label` | string
`position` | number
`values` | object

## Example

```typescript
import type { DatasetRowView } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "dataset_id": null,
  "id": null,
  "label": null,
  "position": null,
  "values": null,
} satisfies DatasetRowView

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as DatasetRowView
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


