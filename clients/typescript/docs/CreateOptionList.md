
# CreateOptionList


## Properties

Name | Type
------------ | -------------
`active` | boolean
`description` | string
`items` | [Array&lt;CreateOptionListItem&gt;](CreateOptionListItem.md)
`key` | string
`name` | string

## Example

```typescript
import type { CreateOptionList } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "active": null,
  "description": null,
  "items": null,
  "key": null,
  "name": null,
} satisfies CreateOptionList

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CreateOptionList
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


