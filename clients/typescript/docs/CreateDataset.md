
# CreateDataset


## Properties

Name | Type
------------ | -------------
`description` | string
`name` | string
`parameters` | [Array&lt;CreateDatasetParameter&gt;](CreateDatasetParameter.md)
`rows` | [Array&lt;CreateDatasetRow&gt;](CreateDatasetRow.md)

## Example

```typescript
import type { CreateDataset } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "description": null,
  "name": null,
  "parameters": null,
  "rows": null,
} satisfies CreateDataset

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CreateDataset
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


