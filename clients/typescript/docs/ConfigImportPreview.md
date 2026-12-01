
# ConfigImportPreview


## Properties

Name | Type
------------ | -------------
`applied` | boolean
`conflicts` | [Array&lt;ConfigChangeItem&gt;](ConfigChangeItem.md)
`creates` | [Array&lt;ConfigChangeItem&gt;](ConfigChangeItem.md)
`dry_run` | boolean
`skipped` | [Array&lt;ConfigChangeItem&gt;](ConfigChangeItem.md)
`strategy` | string
`updates` | [Array&lt;ConfigChangeItem&gt;](ConfigChangeItem.md)

## Example

```typescript
import type { ConfigImportPreview } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "applied": null,
  "conflicts": null,
  "creates": null,
  "dry_run": null,
  "skipped": null,
  "strategy": null,
  "updates": null,
} satisfies ConfigImportPreview

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ConfigImportPreview
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


